#!/usr/bin/env bash
# Build NusaDesk (RustDesk fork) for Linux x86_64 using system libraries
# (pkg-config) instead of vcpkg. Tested on Ubuntu 24.04.
#
#   ./build-nusadesk-linux.sh            # build
#   ./build-nusadesk-linux.sh --run      # build, then launch the app
set -euo pipefail
cd "$(dirname "$0")"

FLUTTER_VERSION=3.24.5
FRB_VERSION=1.80.1
FLUTTER_HOME=${FLUTTER_HOME:-/opt/flutter}

if command -v apt-get >/dev/null; then
  sudo apt-get install -y zip g++ gcc git curl wget nasm yasm libgtk-3-dev clang \
    libxcb-randr0-dev libxdo-dev libxfixes-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libasound2-dev libpulse-dev cmake make libclang-dev llvm-dev ninja-build \
    libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev libpam0g-dev libva-dev \
    libvdpau-dev pkg-config libvpx-dev libyuv-dev libopus-dev libaom-dev \
    libayatana-appindicator3-dev xz-utils unzip
fi

git submodule update --init --recursive

if [ ! -x "$FLUTTER_HOME/bin/flutter" ]; then
  curl -sSL "https://storage.googleapis.com/flutter_infra_release/releases/stable/linux/flutter_linux_${FLUTTER_VERSION}-stable.tar.xz" \
    | sudo tar -xJ -C "$(dirname "$FLUTTER_HOME")"
fi
export PATH="$FLUTTER_HOME/bin:$HOME/.cargo/bin:$PATH"
flutter config --enable-linux-desktop >/dev/null

command -v cargo-expand >/dev/null || cargo install cargo-expand --version 1.0.95 --locked
command -v flutter_rust_bridge_codegen >/dev/null ||
  cargo install flutter_rust_bridge_codegen --version "$FRB_VERSION" --features uuid --locked

(cd flutter && flutter pub get --enforce-lockfile)

# Generated bridge files are gitignored; regenerate them like CI does.
flutter_rust_bridge_codegen --rust-input ./src/flutter_ffi.rs \
  --dart-output ./flutter/lib/generated_bridge.dart \
  --c-output ./flutter/macos/Runner/bridge_generated.h
cp ./flutter/macos/Runner/bridge_generated.h ./flutter/ios/Runner/bridge_generated.h

pkg-config --exists libyuv || export PKG_CONFIG_PATH="$PWD/res/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
cargo build --features flutter,linux-pkg-config --lib --release
(cd flutter && flutter build linux --release)

BUNDLE=flutter/build/linux/x64/release/bundle
echo "Built: $BUNDLE/rustdesk"
if [ "${1:-}" = "--run" ]; then
  "$BUNDLE/rustdesk"
fi
