use std::{
    io,
    sync::{Arc, Mutex},
};

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
use nokhwa::{
    pixel_format::RgbAFormat,
    query,
    utils::{ApiBackend, CameraIndex, RequestedFormat, RequestedFormatType},
    Camera,
};

use base::message_proto::{DisplayInfo, Resolution};

#[cfg(feature = "vram")]
use crate::AdapterDevice;

use crate::common::{bail, ResultType};
use crate::{Frame, TraitCapturer};
#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
use crate::{PixelBuffer, Pixfmt};

pub const PRIMARY_CAMERA_IDX: usize = 0;
lazy_static::lazy_static! {
    static ref SYNC_CAMERA_DISPLAYS: Arc<Mutex<Vec<DisplayInfo>>> = Arc::new(Mutex::new(Vec::new()));
    // Camera behind each entry of SYNC_CAMERA_DISPLAYS: cameras that fail to open are left
    // out of the list, so a display index is not always the camera's own index.
    static ref SYNC_CAMERA_INDICES: Mutex<Vec<u32>> = Mutex::new(Vec::new());
}

#[cfg(target_os = "ios")]
const CAMERA_NOT_SUPPORTED: &str = "This platform doesn't support camera yet";

pub struct Cameras;

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn is_infrared_camera(name: &str) -> bool {
    let name = name.to_lowercase();
    name.contains(" ir ")
        || name.ends_with(" ir")
        || name.contains("infrared")
        || name.contains("windows hello")
}

// pre-condition
pub fn primary_camera_exists() -> bool {
    Cameras::exists(PRIMARY_CAMERA_IDX)
}

/// nokhwa's AVFoundation query uses `AVCaptureDeviceDiscoverySession`, which exists only on
/// macOS 10.15+. Without it `class!` panics, and the release profile aborts the process.
#[cfg(target_os = "macos")]
pub fn is_camera_supported() -> bool {
    objc::runtime::Class::get("AVCaptureDeviceDiscoverySession").is_some()
}

/// AVFoundation requires the camera permission to be requested (and granted) before any
/// other nokhwa call. Blocks up to 30s while the system prompt is shown.
#[cfg(target_os = "macos")]
fn ensure_macos_camera_permission() -> ResultType<()> {
    if nokhwa::nokhwa_check() {
        return Ok(());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let tx = Mutex::new(tx);
    nokhwa::nokhwa_initialize(move |granted| {
        if let Ok(tx) = tx.lock() {
            let _ = tx.send(granted);
        }
    });
    match rx.recv_timeout(std::time::Duration::from_secs(30)) {
        Ok(true) => Ok(()),
        Ok(false) => bail!("Camera permission denied"),
        Err(_) => bail!("Timed out waiting for camera permission"),
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
impl Cameras {
    pub fn all_info() -> ResultType<Vec<DisplayInfo>> {
        #[cfg(target_os = "macos")]
        if !is_camera_supported() {
            return Ok(Vec::new());
        }
        #[cfg(target_os = "macos")]
        ensure_macos_camera_permission()?;
        match query(ApiBackend::Auto) {
            Ok(cameras) => {
                let mut camera_displays = SYNC_CAMERA_DISPLAYS.lock().unwrap();
                camera_displays.clear();
                // FIXME: nokhwa returns duplicate info for one physical camera on linux for now.
                // issue: https://github.com/l1npengtul/nokhwa/issues/171
                // Use only one camera as a temporary hack.
                cfg_if::cfg_if! {
                    if #[cfg(target_os = "linux")] {
                        let Some(info) = cameras.first() else {
                            bail!("No camera found")
                        };
                        // Use index (0) camera as main camera, fallback to the first camera if index (0) is not available.
                        // But maybe we also need to check index (1) or the lowest index camera.
                        //
                        // https://askubuntu.com/questions/234362/how-to-fix-this-problem-where-sometimes-dev-video0-becomes-automatically-dev
                        // https://github.com/rustdesk/rustdesk/pull/12010#issue-3125329069
                        let mut camera_index = info.index().clone();
                        if !matches!(camera_index, CameraIndex::Index(0)) {
                            if cameras.iter().any(|cam| matches!(cam.index(), CameraIndex::Index(0))) {
                                camera_index = CameraIndex::Index(0);
                            }
                        }
                        let camera = Self::create_camera(&camera_index)?;
                        if let CameraIndex::Index(i) = camera_index {
                            *SYNC_CAMERA_INDICES.lock().unwrap() = vec![i];
                        }
                        let resolution = camera.resolution();
                        let (width, height) = (resolution.width() as i32, resolution.height() as i32);
                        camera_displays.push(DisplayInfo {
                            x: 0,
                            y: 0,
                            name: info.human_name().clone(),
                            width,
                            height,
                            online: true,
                            cursor_embedded: false,
                            scale:1.0,
                            original_resolution: Some(Resolution {
                                width,
                                height,
                                ..Default::default()
                            }).into(),
                            ..Default::default()
                        });
                    } else {
                        let mut x = 0;
                        let mut indices = Vec::new();
                        // Many laptops also list a Windows Hello (infrared) camera, which shows
                        // no usable picture: put such cameras after the others.
                        let mut cameras = cameras.clone();
                        cameras.sort_by_key(|info| is_infrared_camera(&info.human_name()));
                        for info in &cameras {
                            // One camera that cannot be opened (busy, IR-only, unsupported
                            // format) must not hide the others.
                            let camera = match Self::create_camera(info.index()) {
                                Ok(camera) => camera,
                                Err(e) => {
                                    hbb_common::log::warn!("skip camera {}: {}", info.human_name(), e);
                                    continue;
                                }
                            };
                            if let CameraIndex::Index(i) = info.index() {
                                indices.push(*i);
                            } else {
                                indices.push(camera_displays.len() as u32);
                            }
                            let resolution = camera.resolution();
                            let (width, height) = (resolution.width() as i32, resolution.height() as i32);
                            camera_displays.push(DisplayInfo {
                                x,
                                y: 0,
                                name: info.human_name().clone(),
                                width,
                                height,
                                online: true,
                                cursor_embedded: false,
                                scale:1.0,
                                original_resolution: Some(Resolution {
                                    width,
                                    height,
                                    ..Default::default()
                                }).into(),
                                ..Default::default()
                            });
                            x += width;
                        }
                        *SYNC_CAMERA_INDICES.lock().unwrap() = indices;
                    }
                }
                Ok(camera_displays.clone())
            }
            Err(e) => {
                bail!("Query cameras error: {}", e)
            }
        }
    }

    pub fn exists(index: usize) -> bool {
        #[cfg(target_os = "macos")]
        if !is_camera_supported() || !nokhwa::nokhwa_check() {
            return false;
        }
        match query(ApiBackend::Auto) {
            Ok(cameras) => index < cameras.len(),
            _ => return false,
        }
    }

    fn format_types() -> Vec<RequestedFormatType> {
        if cfg!(target_os = "linux") {
            vec![RequestedFormatType::None]
        } else {
            // Built-in laptop cameras often cannot deliver their highest resolution in a
            // format that can be decoded: fall back to other formats, then the driver default.
            vec![
                RequestedFormatType::AbsoluteHighestResolution,
                RequestedFormatType::AbsoluteHighestFrameRate,
                RequestedFormatType::None,
            ]
        }
    }

    fn create_camera(index: &CameraIndex) -> ResultType<Camera> {
        Self::create_camera_ex(index, false)
    }

    /// With `open`, the camera's stream is opened too, and a format whose stream cannot be
    /// opened is skipped (Windows only, where this happens with built-in cameras).
    fn create_camera_ex(index: &CameraIndex, open: bool) -> ResultType<Camera> {
        #[cfg(target_os = "macos")]
        if !is_camera_supported() {
            bail!("Camera is not supported on this macOS version");
        }
        #[cfg(target_os = "macos")]
        if !nokhwa::nokhwa_check() {
            bail!("Camera permission not granted");
        }
        let open = open && cfg!(target_os = "windows");
        let mut last_err = String::new();
        for format_type in Self::format_types() {
            match Camera::new(index.clone(), RequestedFormat::new::<RgbAFormat>(format_type)) {
                Ok(mut camera) => {
                    if !open {
                        return Ok(camera);
                    }
                    match camera.open_stream() {
                        Ok(()) => return Ok(camera),
                        Err(e) => {
                            last_err = format!("{format_type}: open stream: {e}");
                            hbb_common::log::warn!("camera{}: {}", index, last_err);
                        }
                    }
                }
                Err(e) => {
                    last_err = format!("{format_type}: {e}");
                    hbb_common::log::warn!("camera{}: {}", index, last_err);
                }
            }
        }
        bail!("create camera{} error: {}", index, last_err)
    }

    /// The camera behind display `display_idx` of the list `all_info` returned.
    fn camera_index(display_idx: usize) -> CameraIndex {
        let indices = SYNC_CAMERA_INDICES.lock().unwrap();
        CameraIndex::Index(
            indices
                .get(display_idx)
                .copied()
                .unwrap_or(display_idx as u32),
        )
    }

    pub fn get_camera_resolution(index: usize) -> ResultType<Resolution> {
        // The camera may already be streaming: use the size found when it was listed.
        if let Some(d) = SYNC_CAMERA_DISPLAYS.lock().unwrap().get(index) {
            return Ok(Resolution {
                width: d.width,
                height: d.height,
                ..Default::default()
            });
        }
        let index = Self::camera_index(index);
        let camera = Self::create_camera(&index)?;
        let resolution = camera.resolution();
        Ok(Resolution {
            width: resolution.width() as i32,
            height: resolution.height() as i32,
            ..Default::default()
        })
    }

    pub fn get_sync_cameras() -> Vec<DisplayInfo> {
        SYNC_CAMERA_DISPLAYS.lock().unwrap().clone()
    }

    pub fn get_capturer(current: usize) -> ResultType<Box<dyn TraitCapturer>> {
        Ok(Box::new(CameraCapturer::new(current)?))
    }
}

#[cfg(target_os = "ios")]
impl Cameras {
    pub fn all_info() -> ResultType<Vec<DisplayInfo>> {
        return Ok(Vec::new());
    }

    pub fn exists(_index: usize) -> bool {
        false
    }

    pub fn get_camera_resolution(_index: usize) -> ResultType<Resolution> {
        bail!(CAMERA_NOT_SUPPORTED);
    }

    pub fn get_sync_cameras() -> Vec<DisplayInfo> {
        vec![]
    }

    pub fn get_capturer(_current: usize) -> ResultType<Box<dyn TraitCapturer>> {
        bail!(CAMERA_NOT_SUPPORTED);
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
pub struct CameraCapturer {
    camera: Camera,
    data: Vec<u8>,
    last_data: Vec<u8>, // for faster compare and copy
}

#[cfg(target_os = "ios")]
pub struct CameraCapturer;

impl CameraCapturer {
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    fn new(current: usize) -> ResultType<Self> {
        let index = Cameras::camera_index(current);
        let camera = Cameras::create_camera_ex(&index, true)?;
        Ok(CameraCapturer {
            camera,
            data: Vec::new(),
            last_data: Vec::new(),
        })
    }

    #[allow(dead_code)]
    #[cfg(target_os = "ios")]
    fn new(_current: usize) -> ResultType<Self> {
        bail!(CAMERA_NOT_SUPPORTED);
    }
}

// Android opens one camera at a time: the capturer started last owns the frames.
#[cfg(target_os = "android")]
static ANDROID_ACTIVE_CAMERA: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(usize::MAX);

#[cfg(target_os = "android")]
impl Cameras {
    fn android_cameras() -> Vec<DisplayInfo> {
        crate::android::ffi::get_cameras()
            .into_iter()
            .map(|c| DisplayInfo {
                x: 0,
                y: 0,
                name: c.name,
                width: c.width as _,
                height: c.height as _,
                online: true,
                cursor_embedded: false,
                scale: 1.0,
                original_resolution: Some(Resolution {
                    width: c.width as _,
                    height: c.height as _,
                    ..Default::default()
                })
                .into(),
                ..Default::default()
            })
            .collect()
    }

    pub fn all_info() -> ResultType<Vec<DisplayInfo>> {
        let displays = Self::android_cameras();
        *SYNC_CAMERA_DISPLAYS.lock().unwrap() = displays.clone();
        *SYNC_CAMERA_INDICES.lock().unwrap() = (0..displays.len() as u32).collect();
        Ok(displays)
    }

    pub fn exists(index: usize) -> bool {
        index < crate::android::ffi::get_cameras().len()
    }

    pub fn get_camera_resolution(index: usize) -> ResultType<Resolution> {
        match crate::android::ffi::get_cameras().get(index) {
            Some(c) => Ok(Resolution {
                width: c.width as _,
                height: c.height as _,
                ..Default::default()
            }),
            None => bail!("No camera found at index {}", index),
        }
    }

    pub fn get_sync_cameras() -> Vec<DisplayInfo> {
        let cameras = SYNC_CAMERA_DISPLAYS.lock().unwrap().clone();
        if cameras.is_empty() {
            return Self::all_info().unwrap_or_default();
        }
        cameras
    }

    pub fn get_capturer(current: usize) -> ResultType<Box<dyn TraitCapturer>> {
        Ok(Box::new(CameraCapturer::new(current)?))
    }
}

/// Frames come from MainService's camera capture as packed I420 and leave as RGBA.
#[cfg(target_os = "android")]
pub struct CameraCapturer {
    index: usize,
    width: usize,
    height: usize,
    i420: Vec<u8>,
    last: Vec<u8>,
    rgba: Vec<u8>,
}

#[cfg(target_os = "android")]
impl CameraCapturer {
    fn new(current: usize) -> ResultType<Self> {
        let Some(camera) = crate::android::ffi::get_cameras().into_iter().nth(current) else {
            bail!("No camera found at index {}", current);
        };
        let index = current.to_string();
        if let Err(e) =
            crate::android::ffi::call_main_service_set_by_name("start_camera", Some(&index), None)
        {
            bail!("Failed to start the camera: {:?}", e);
        }
        ANDROID_ACTIVE_CAMERA.store(current, std::sync::atomic::Ordering::SeqCst);
        Ok(CameraCapturer {
            index: current,
            width: camera.width,
            height: camera.height,
            i420: Vec::new(),
            last: Vec::new(),
            rgba: Vec::new(),
        })
    }
}

#[cfg(target_os = "android")]
impl Drop for CameraCapturer {
    fn drop(&mut self) {
        // MainService ignores this when another camera has been started since.
        let index = self.index.to_string();
        crate::android::ffi::call_main_service_set_by_name("stop_camera", Some(&index), None).ok();
    }
}

impl TraitCapturer for CameraCapturer {
    #[cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
    fn frame<'a>(&'a mut self, _timeout: std::time::Duration) -> std::io::Result<Frame<'a>> {
        // TODO: move this check outside `frame`.
        if !self.camera.is_stream_open() {
            if let Err(e) = self.camera.open_stream() {
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    format!("Camera open stream error: {}", e),
                ));
            }
        }
        match self.camera.frame() {
            Ok(buffer) => {
                match buffer.decode_image::<RgbAFormat>() {
                    Ok(decoded) => {
                        self.data = decoded.as_raw().to_vec();
                        crate::would_block_if_equal(&mut self.last_data, &self.data)?;
                        cfg_if::cfg_if! {
                            if #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))] {
                                Ok(Frame::PixelBuffer(PixelBuffer::new(
                                    &self.data,
                                    Pixfmt::RGBA,
                                    decoded.width() as usize,
                                    decoded.height() as usize,
                                )))
                            } else {
                                Err(io::Error::new(
                                    io::ErrorKind::Other,
                                    format!("Camera is not supported on this platform yet"),
                                ))
                            }
                        }
                    }
                    Err(e) => Err(io::Error::new(
                        io::ErrorKind::Other,
                        format!("Camera frame decode error: {}", e),
                    )),
                }
            }
            Err(e) => Err(io::Error::new(
                io::ErrorKind::Other,
                format!("Camera frame error: {}", e),
            )),
        }
    }

    #[cfg(target_os = "android")]
    fn frame<'a>(&'a mut self, _timeout: std::time::Duration) -> std::io::Result<Frame<'a>> {
        if ANDROID_ACTIVE_CAMERA.load(std::sync::atomic::Ordering::SeqCst) != self.index
            || crate::android::ffi::get_camera_raw(&mut self.i420, &mut self.last).is_none()
        {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let (w, h) = (self.width, self.height);
        let (cw, ch) = ((w + 1) / 2, (h + 1) / 2);
        if self.i420.len() != w * h + 2 * cw * ch {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.rgba.resize(w * h * 4, 0);
        let y = self.i420.as_ptr();
        unsafe {
            let u = y.add(w * h);
            let v = u.add(cw * ch);
            crate::I420ToABGR(
                y,
                w as _,
                u,
                cw as _,
                v,
                cw as _,
                self.rgba.as_mut_ptr(),
                (w * 4) as _,
                w as _,
                h as _,
            );
        }
        Ok(Frame::PixelBuffer(crate::PixelBuffer::new(&self.rgba, w, h)))
    }

    #[cfg(target_os = "ios")]
    fn frame<'a>(&'a mut self, _timeout: std::time::Duration) -> std::io::Result<Frame<'a>> {
        Err(io::Error::new(
            io::ErrorKind::Other,
            CAMERA_NOT_SUPPORTED.to_string(),
        ))
    }

    #[cfg(windows)]
    fn is_gdi(&self) -> bool {
        true
    }

    #[cfg(windows)]
    fn set_gdi(&mut self) -> bool {
        true
    }

    #[cfg(feature = "vram")]
    fn device(&self) -> AdapterDevice {
        AdapterDevice::default()
    }

    #[cfg(feature = "vram")]
    fn set_output_texture(&mut self, _texture: bool) {}
}
