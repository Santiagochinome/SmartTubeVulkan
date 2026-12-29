package com.liskovsoft.smartyoutubetv2.tv.ui.widgets.complexcardview;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.SoundPool;

import com.liskovsoft.sharedutils.helpers.Helpers;
import com.liskovsoft.smartyoutubetv2.tv.R;

/**
 * Plays the short blip (cardNavigationSound theme attr) when a video card becomes focused.
 * A single SoundPool shared by every card. Left null/no-op for the 8 color schemes that don't
 * define the attr, so there's no SoundPool creation or per-frame cost there.
 */
final class NavigationSoundPlayer {
    private static SoundPool sSoundPool;
    private static int sSoundId = -1;
    private static volatile boolean sSoundReady;
    private static boolean sResolved;

    static void playOnFocus(Context context) {
        if (!sResolved) {
            resolve(context);
        }

        if (sSoundPool != null && sSoundReady) {
            sSoundPool.play(sSoundId, 0.6f, 0.6f, 0, 0, 1f);
        }
    }

    private static void resolve(Context context) {
        sResolved = true;

        int resId = Helpers.getThemeAttr(context, R.attr.cardNavigationSound);

        if (resId == 0) {
            return;
        }

        AudioAttributes attributes = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build();

        sSoundPool = new SoundPool.Builder()
                .setMaxStreams(4)
                .setAudioAttributes(attributes)
                .build();

        // load() decodes asynchronously; play() is a silent no-op until this fires, which for a
        // ~7KB clip is near-instant, but worth tracking properly rather than racing it.
        sSoundPool.setOnLoadCompleteListener((pool, sampleId, status) -> {
            if (status == 0) {
                sSoundReady = true;
            }
        });

        sSoundId = sSoundPool.load(context.getApplicationContext(), resId, 1);
    }

    private NavigationSoundPlayer() {
    }
}
