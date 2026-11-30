#!/bin/bash
set -e
TOP="${ANDROID_BUILD_TOP:-$(cd "$(dirname "$0")/../../../.." && pwd)}"
exec "$TOP/prebuilts/clang/host/linux-x86/clang-r596125/bin/clang" \
  --target=aarch64-linux-android37 \
  -fuse-ld=lld \
  -nostdlib \
  -Wl,-dynamic-linker,/system/bin/linker64 \
  -Wl,--gc-sections \
  "$TOP/out/soong/.intermediates/bionic/libc/crtbegin_dynamic/android_arm64_armv8-a_apex31/addrsig/crtbegin_dynamic.o" \
  "$@" \
  -L"$TOP/out/soong/.intermediates/bionic/libc/libc/android_vendor_arm64_armv8-a_shared/before_final_validations" -L"$TOP/out/soong/.intermediates/bionic/libm/libm/android_vendor_arm64_armv8-a_shared/before_final_validations" -L"$TOP/out/soong/.intermediates/bionic/libdl/libdl/android_vendor_arm64_armv8-a_shared/before_final_validations" -L"$TOP/out/soong/.intermediates/system/logging/liblog/liblog/android_vendor_arm64_armv8-a_shared/before_final_validations" -L"$TOP/out/target/product/ss8916/system/lib64" \
  -lbinder_ndk -llog -lc -lm -ldl \
  "$TOP/prebuilts/clang/host/linux-x86/clang-r596125/lib/clang/22/lib/linux/libclang_rt.builtins-aarch64-android.a" \
  "$TOP/out/soong/.intermediates/bionic/libc/crtend_android/android_ramdisk_arm64_armv8-a/crtend_android.o"
