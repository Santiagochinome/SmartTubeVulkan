package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.SoundPool;

import com.liskovsoft.smartyoutubetv2.tv.R;

/** El mismo blip que suena en las tarjetas del esquema Aero Glass. */
final class NavigationBlip {
    private static SoundPool sPool;
    private static int sSound;

    /** Carga el sonido la primera vez; conviene llamarlo antes de la primera tecla. */
    static void load(Context context) {
        if (sPool != null) {
            return;
        }
        sPool = new SoundPool.Builder()
                .setMaxStreams(4)
                .setAudioAttributes(new AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                        .build())
                .build();
        sSound = sPool.load(context.getApplicationContext(), R.raw.aero_nav_blip, 1);
    }

    static void play() {
        if (sPool != null) {
            sPool.play(sSound, 0.6f, 0.6f, 0, 0, 1f); // no hace nada si todavia no termino de cargar
        }
    }

    private NavigationBlip() {
    }
}
