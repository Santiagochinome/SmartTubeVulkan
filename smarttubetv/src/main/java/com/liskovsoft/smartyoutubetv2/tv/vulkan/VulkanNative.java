package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.view.Surface;

/** Puerta a vulkan-grid/rust (libvkgrid.so). */
final class VulkanNative {
    static {
        System.loadLibrary("vkgrid");
    }

    static native void nativeStart(int screen, Surface surface, byte[] atlas, int width, int height);

    static native void nativeStop(int screen);

    /** true si el foco se movio. */
    static native boolean nativeKey(int code);

    static native int nativeOk();

    static native int nativeCursor();

    static native boolean nativeBack();

    static native void nativeData(byte[] utf8, int length);

    static native int nativeNextRequest();

    static native void nativeThumb(int id, byte[] rgba);
}
