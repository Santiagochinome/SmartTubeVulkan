package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.app.Activity;
import android.media.MediaPlayer;
import android.net.Uri;
import android.util.Log;
import android.view.Gravity;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import com.liskovsoft.smartyoutubetv2.tv.R;

/**
 * Algunas cajas (MStar) se quedan refrescando al ritmo del último video de 25 cuadros. Reproducir un instante un
 * clip diminuto de 60 cuadros, del color del fondo, las devuelve a su ritmo normal.
 */
final class RateReset {
    private RateReset() {
    }

    static void play(Activity activity) {
        SurfaceView view = new SurfaceView(activity);
        view.setZOrderMediaOverlay(true);
        view.setFocusable(false);
        view.getHolder().addCallback(new SurfaceHolder.Callback() {
            private MediaPlayer mPlayer;

            @Override
            public void surfaceCreated(SurfaceHolder holder) {
                mPlayer = MediaPlayer.create(activity,
                        Uri.parse("android.resource://" + activity.getPackageName() + "/" + R.raw.vk_ritmo60), holder);
                if (mPlayer == null) {
                    Log.i("VKGRID", "ritmo: no se pudo abrir el clip");
                    view.post(() -> remove(view));
                    return;
                }
                mPlayer.setOnCompletionListener(p -> remove(view));
                mPlayer.start();
                Log.i("VKGRID", "ritmo: clip de 60");
            }

            @Override
            public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            }

            @Override
            public void surfaceDestroyed(SurfaceHolder holder) {
                if (mPlayer != null) {
                    mPlayer.release();
                    mPlayer = null;
                }
            }
        });
        activity.addContentView(view, new FrameLayout.LayoutParams(16, 10, Gravity.BOTTOM | Gravity.END));
    }

    private static void remove(SurfaceView view) {
        if (view.getParent() != null) {
            ((ViewGroup) view.getParent()).removeView(view);
        }
    }
}
