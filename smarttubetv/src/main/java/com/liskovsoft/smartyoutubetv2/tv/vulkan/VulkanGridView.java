package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.util.Log;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

import androidx.core.content.res.ResourcesCompat;

import com.bumptech.glide.Glide;
import com.bumptech.glide.RequestManager;
import com.bumptech.glide.request.FutureTarget;
import com.liskovsoft.smartyoutubetv2.tv.R;

import java.nio.ByteBuffer;
import java.nio.charset.Charset;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Superficie donde dibuja Rust. Carga las miniaturas solo mientras esta visible. */
@SuppressLint("ViewConstructor")
class VulkanGridView extends SurfaceView implements SurfaceHolder.Callback {
    interface ImageSource {
        String url(int id);
    }

    private static final String TAG = "VKGRID";
    private static final int CELL_W = 32;
    private static final int CELL_H = 64;
    private static final int COLS = 16;
    private static final int ROWS = 14;
    private static final int THUMB_W = 480;
    private static final int THUMB_H = 270;
    private static final int LOADERS = 3;
    private static byte[] sAtlas;

    private final int mScreen;
    private final ImageSource mImages;
    private AtomicBoolean mAlive;

    VulkanGridView(Context context, int screen, ImageSource images) {
        super(context);
        mScreen = screen;
        mImages = images;
        if (screen != 0) { // encima del video, con transparencia
            setZOrderOnTop(true);
            getHolder().setFormat(PixelFormat.TRANSLUCENT);
            // a 720p y escalado por la caja: la capa comparte GPU con el video
            getHolder().setFixedSize(1280, 720);
        }
        getHolder().addCallback(this);
    }

    /** Ver el formato en vulkan-grid/rust/src/data.rs. */
    void publish(String text) {
        byte[] utf8 = text.getBytes(Charset.forName("UTF-8"));
        VulkanNative.nativeData(utf8, utf8.length);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        stopLoading();
        if (sAtlas == null) {
            sAtlas = buildAtlas();
        }
        VulkanNative.nativeStart(mScreen, holder.getSurface(), sAtlas, COLS * CELL_W, ROWS * CELL_H);
        AtomicBoolean alive = new AtomicBoolean(true);
        mAlive = alive;
        for (int i = 0; i < LOADERS; i++) {
            Thread loader = new Thread(() -> loadThumbnails(alive), "miniaturas-" + i);
            loader.setPriority(Thread.MIN_PRIORITY);
            loader.start();
        }
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        stopLoading();
        VulkanNative.nativeStop(mScreen);
    }

    private void stopLoading() {
        if (mAlive != null) {
            mAlive.set(false);
        }
    }

    private void loadThumbnails(AtomicBoolean alive) {
        while (alive.get()) {
            int id = VulkanNative.nativeNextRequest();
            if (id >= 0) {
                byte[] pixels = pixels(mImages.url(id));
                if (alive.get()) {
                    VulkanNative.nativeThumb(id, pixels);
                }
            } else {
                try {
                    Thread.sleep(15);
                } catch (InterruptedException e) {
                    return;
                }
            }
        }
    }

    /** RGBA de 480x270; gris si la descarga falla, para no reintentar sin fin. */
    private byte[] pixels(String url) {
        Bitmap target = Bitmap.createBitmap(THUMB_W, THUMB_H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(target);
        canvas.drawColor(Color.rgb(26, 34, 51));
        RequestManager glide = Glide.with(getContext().getApplicationContext());
        FutureTarget<Bitmap> request = glide.asBitmap().load(url).submit(THUMB_W, THUMB_H);
        try {
            Bitmap source = request.get(15, TimeUnit.SECONDS);
            // recorte centrado a 16:9
            int w = source.getWidth();
            int h = source.getHeight();
            int cw = Math.min(w, h * 16 / 9);
            int ch = Math.min(h, w * 9 / 16);
            Rect from = new Rect((w - cw) / 2, (h - ch) / 2, (w + cw) / 2, (h + ch) / 2);
            canvas.drawBitmap(source, from, new Rect(0, 0, THUMB_W, THUMB_H), new Paint(Paint.FILTER_BITMAP_FLAG));
        } catch (Exception e) {
            Log.w(TAG, "miniatura: " + e);
        } finally {
            glide.clear(request); // ya copiada: Glide puede reutilizar esa memoria
        }
        byte[] rgba = new byte[THUMB_W * THUMB_H * 4];
        target.copyPixelsToBuffer(ByteBuffer.wrap(rgba));
        target.recycle();
        return rgba;
    }

    /** Latin-1 (32..255) en VT323, en una textura de un canal. */
    private byte[] buildAtlas() {
        Bitmap bitmap = Bitmap.createBitmap(COLS * CELL_W, ROWS * CELL_H, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(bitmap);
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setColor(Color.WHITE);
        Typeface font = ResourcesCompat.getFont(getContext(), R.font.vt323_regular);
        paint.setTypeface(font);
        paint.setTextSize(64);
        paint.setTextAlign(Paint.Align.CENTER);
        for (int i = 0; i < 224; i++) {
            canvas.drawText(String.valueOf((char) (32 + i)),
                    (i % COLS) * CELL_W + CELL_W / 2f, (i / COLS) * CELL_H + 50, paint);
        }
        int[] argb = new int[bitmap.getWidth() * bitmap.getHeight()];
        bitmap.getPixels(argb, 0, bitmap.getWidth(), 0, 0, bitmap.getWidth(), bitmap.getHeight());
        byte[] alpha = new byte[argb.length];
        for (int i = 0; i < argb.length; i++) {
            alpha[i] = (byte) (argb[i] >>> 24);
        }
        bitmap.recycle();
        return alpha;
    }
}
