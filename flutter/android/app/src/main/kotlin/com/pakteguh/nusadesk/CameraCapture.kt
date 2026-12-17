package com.pakteguh.nusadesk

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.ImageFormat
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.media.Image
import android.media.ImageReader
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.util.Log
import android.util.Size
import androidx.core.content.ContextCompat
import ffi.FFI
import java.nio.ByteBuffer

/**
 * NusaDesk: shares the device camera with a "View camera" session.
 *
 * Frames are read with Camera2 as YUV_420_888, packed into I420 (Y, then U, then V, no
 * padding) and handed to Rust, which turns them into RGBA for the encoder.
 */
object CameraCapture {
    private const val TAG = "NusaDeskCamera"
    private const val MAX_WIDTH = 1280
    private const val MAX_HEIGHT = 720
    private const val MIN_FRAME_INTERVAL_MS = 66L // about 15 frames per second

    private var cameraId: String? = null
    private var size: Size? = null

    private var thread: HandlerThread? = null
    private var handler: Handler? = null
    private var device: CameraDevice? = null
    private var session: CameraCaptureSession? = null
    private var reader: ImageReader? = null
    private var buffer: ByteBuffer? = null
    private var lastFrameAt = 0L
    private val lock = Any()

    fun hasPermission(context: Context): Boolean =
        ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) ==
            PackageManager.PERMISSION_GRANTED

    /** Picks the back camera (or the first one) and a frame size, and tells Rust. */
    fun refreshInfo(context: Context) {
        synchronized(lock) {
            if (device != null) {
                return
            }
            cameraId = null
            size = null
            try {
                if (hasPermission(context)) {
                    val manager = context.getSystemService(Context.CAMERA_SERVICE) as CameraManager
                    val ids = manager.cameraIdList
                    val id = ids.firstOrNull {
                        manager.getCameraCharacteristics(it)
                            .get(CameraCharacteristics.LENS_FACING) ==
                            CameraCharacteristics.LENS_FACING_BACK
                    } ?: ids.firstOrNull()
                    if (id != null) {
                        val map = manager.getCameraCharacteristics(id)
                            .get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
                        val chosen = map?.getOutputSizes(ImageFormat.YUV_420_888)
                            ?.filter {
                                it.width <= MAX_WIDTH && it.height <= MAX_HEIGHT &&
                                    it.width % 2 == 0 && it.height % 2 == 0
                            }
                            ?.maxByOrNull { it.width * it.height }
                        if (chosen != null) {
                            cameraId = id
                            size = chosen
                        }
                    }
                }
            } catch (e: Exception) {
                Log.e(TAG, "Failed to read the camera list", e)
            }
            val s = size
            FFI.setCameraInfo(s?.width ?: 0, s?.height ?: 0)
        }
    }

    @SuppressLint("MissingPermission")
    fun start(context: Context): Boolean {
        refreshInfo(context)
        synchronized(lock) {
            if (device != null) {
                return true
            }
            val id = cameraId ?: return false
            val s = size ?: return false
            try {
                val t = HandlerThread(TAG).also { it.start() }
                val h = Handler(t.looper)
                thread = t
                handler = h
                buffer = ByteBuffer.allocateDirect(s.width * s.height * 3 / 2)
                val r = ImageReader.newInstance(s.width, s.height, ImageFormat.YUV_420_888, 2)
                r.setOnImageAvailableListener({ onImage(it) }, h)
                reader = r
                FFI.setFrameRawEnable("camera", true)
                val manager = context.getSystemService(Context.CAMERA_SERVICE) as CameraManager
                manager.openCamera(id, object : CameraDevice.StateCallback() {
                    override fun onOpened(camera: CameraDevice) {
                        synchronized(lock) {
                            if (reader == null) {
                                // Stopped while the camera was opening.
                                camera.close()
                                return
                            }
                            device = camera
                        }
                        startSession(camera, r, h)
                    }

                    override fun onDisconnected(camera: CameraDevice) {
                        Log.w(TAG, "Camera disconnected")
                        stop()
                    }

                    override fun onError(camera: CameraDevice, error: Int) {
                        Log.e(TAG, "Camera error $error")
                        stop()
                    }
                }, h)
                Log.d(TAG, "Camera $id opening at ${s.width}x${s.height}")
                return true
            } catch (e: Exception) {
                Log.e(TAG, "Failed to start the camera", e)
            }
        }
        stop()
        return false
    }

    @Suppress("DEPRECATION")
    private fun startSession(camera: CameraDevice, r: ImageReader, h: Handler) {
        try {
            camera.createCaptureSession(
                listOf(r.surface),
                object : CameraCaptureSession.StateCallback() {
                    override fun onConfigured(s: CameraCaptureSession) {
                        synchronized(lock) {
                            if (device == null) {
                                s.close()
                                return
                            }
                            session = s
                        }
                        try {
                            val request = camera.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW)
                            request.addTarget(r.surface)
                            s.setRepeatingRequest(request.build(), null, h)
                        } catch (e: Exception) {
                            Log.e(TAG, "Failed to start the camera preview", e)
                        }
                    }

                    override fun onConfigureFailed(s: CameraCaptureSession) {
                        Log.e(TAG, "Camera session configuration failed")
                        stop()
                    }
                },
                h
            )
        } catch (e: Exception) {
            Log.e(TAG, "Failed to create the camera session", e)
            stop()
        }
    }

    fun stop() {
        synchronized(lock) {
            FFI.setFrameRawEnable("camera", false)
            try {
                session?.close()
            } catch (e: Exception) {
            }
            try {
                device?.close()
            } catch (e: Exception) {
            }
            try {
                reader?.close()
            } catch (e: Exception) {
            }
            thread?.quitSafely()
            session = null
            device = null
            reader = null
            thread = null
            handler = null
            buffer = null
        }
    }

    private fun onImage(r: ImageReader) {
        val image = try {
            r.acquireLatestImage()
        } catch (e: Exception) {
            null
        } ?: return
        try {
            val now = SystemClock.elapsedRealtime()
            if (now - lastFrameAt < MIN_FRAME_INTERVAL_MS) {
                return
            }
            lastFrameAt = now
            val out = buffer ?: return
            if (packI420(image, out)) {
                FFI.onCameraFrameUpdate(out)
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to read a camera frame", e)
        } finally {
            image.close()
        }
    }

    private fun packI420(image: Image, out: ByteBuffer): Boolean {
        val width = image.width
        val height = image.height
        val s = size ?: return false
        if (width != s.width || height != s.height || image.planes.size < 3) {
            return false
        }
        out.clear()
        copyPlane(image.planes[0], width, height, out)
        copyPlane(image.planes[1], width / 2, height / 2, out)
        copyPlane(image.planes[2], width / 2, height / 2, out)
        out.rewind()
        return true
    }

    private fun copyPlane(plane: Image.Plane, width: Int, height: Int, out: ByteBuffer) {
        val src = plane.buffer
        val rowStride = plane.rowStride
        val pixelStride = plane.pixelStride
        if (pixelStride == 1) {
            val row = ByteArray(width)
            for (y in 0 until height) {
                src.position(y * rowStride)
                src.get(row, 0, width)
                out.put(row)
            }
        } else {
            for (y in 0 until height) {
                val base = y * rowStride
                for (x in 0 until width) {
                    out.put(src.get(base + x * pixelStride))
                }
            }
        }
    }
}
