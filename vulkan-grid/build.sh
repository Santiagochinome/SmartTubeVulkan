#!/usr/bin/env bash
# Compila shaders y la biblioteca Rust y la deja en jniLibs de SmartTube. El APK lo arma Gradle.
set -euo pipefail
cd "$(dirname "$0")"

NDK="$HOME/AppData/Local/Android/Sdk/ndk/28.2.13676358"
export PATH="$PATH:$HOME/.cargo/bin"

for s in vert frag; do
    "$NDK/shader-tools/windows-x86_64/glslc.exe" rust/shaders/quad.$s -o rust/shaders/quad.$s.spv
done

export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$(cygpath -w "$NDK/toolchains/llvm/prebuilt/windows-x86_64/bin/armv7a-linux-androideabi24-clang.cmd")"
(cd rust && cargo +stable-x86_64-pc-windows-gnu build --release --target armv7-linux-androideabi)

mkdir -p ../smarttubetv/src/main/jniLibs/armeabi-v7a
cp rust/target/armv7-linux-androideabi/release/libvkgrid.so ../smarttubetv/src/main/jniLibs/armeabi-v7a/
