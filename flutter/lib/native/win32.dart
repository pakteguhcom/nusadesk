import 'dart:ffi' hide Size;
import 'dart:io' show Platform;

import 'package:ffi/ffi.dart';

import 'package:win32/win32.dart' as win32;

/// Get windows target build number.
///
/// [Note]
/// Please use this function wrapped with `Platform.isWindows`.
int getWindowsTargetBuildNumber_() {
  final rtlGetVersion = DynamicLibrary.open('ntdll.dll').lookupFunction<
      Void Function(Pointer<win32.OSVERSIONINFOEX>),
      void Function(Pointer<win32.OSVERSIONINFOEX>)>('RtlGetVersion');
  final osVersionInfo = _getOSVERSIONINFOEXPointer();
  rtlGetVersion(osVersionInfo);
  int buildNumber = osVersionInfo.ref.dwBuildNumber;
  calloc.free(osVersionInfo);
  return buildNumber;
}

/// Get Windows OS version pointer
///
/// [Note]
/// Please use this function wrapped with `Platform.isWindows`.
Pointer<win32.OSVERSIONINFOEX> _getOSVERSIONINFOEXPointer() {
  final pointer = calloc<win32.OSVERSIONINFOEX>();
  pointer.ref
    ..dwOSVersionInfoSize = sizeOf<win32.OSVERSIONINFOEX>()
    ..dwBuildNumber = 0
    ..dwMajorVersion = 0
    ..dwMinorVersion = 0
    ..dwPlatformId = 0
    ..szCSDVersion = ''
    ..wServicePackMajor = 0
    ..wServicePackMinor = 0
    ..wSuiteMask = 0
    ..wProductType = 0
    ..wReserved = 0;
  return pointer;
}

// NusaDesk: "Start NusaDesk when Windows starts", as a value under the user's
// Run key pointing at this executable (works for the installed and the portable exe).
const _kRunKey = r'Software\Microsoft\Windows\CurrentVersion\Run';
const _kRunValue = 'NusaDesk';

/// Please use this function wrapped with `Platform.isWindows`.
bool isStartWithWindows_() {
  final phk = calloc<IntPtr>();
  final subKey = _kRunKey.toNativeUtf16();
  final name = _kRunValue.toNativeUtf16();
  try {
    if (win32.RegOpenKeyEx(
            win32.HKEY_CURRENT_USER, subKey, 0, win32.KEY_READ, phk) !=
        win32.ERROR_SUCCESS) {
      return false;
    }
    final r = win32.RegQueryValueEx(
        phk.value, name, nullptr, nullptr, nullptr, nullptr);
    win32.RegCloseKey(phk.value);
    return r == win32.ERROR_SUCCESS;
  } finally {
    calloc.free(phk);
    calloc.free(subKey);
    calloc.free(name);
  }
}

/// Please use this function wrapped with `Platform.isWindows`.
bool setStartWithWindows_(bool enable) {
  final exePath = Platform.resolvedExecutable;
  final phk = calloc<IntPtr>();
  final subKey = _kRunKey.toNativeUtf16();
  final name = _kRunValue.toNativeUtf16();
  final data = '"$exePath"'.toNativeUtf16();
  try {
    if (win32.RegOpenKeyEx(win32.HKEY_CURRENT_USER, subKey, 0,
            win32.KEY_SET_VALUE, phk) !=
        win32.ERROR_SUCCESS) {
      return false;
    }
    final int r;
    if (enable) {
      // REG_SZ size in bytes, including the terminating NUL.
      final bytes = ('"$exePath"'.length + 1) * 2;
      r = win32.RegSetValueEx(
          phk.value, name, 0, win32.REG_SZ, data.cast<Uint8>(), bytes);
    } else {
      final d = win32.RegDeleteValue(phk.value, name);
      r = d == win32.ERROR_FILE_NOT_FOUND ? win32.ERROR_SUCCESS : d;
    }
    win32.RegCloseKey(phk.value);
    return r == win32.ERROR_SUCCESS;
  } finally {
    calloc.free(phk);
    calloc.free(subKey);
    calloc.free(name);
    calloc.free(data);
  }
}
