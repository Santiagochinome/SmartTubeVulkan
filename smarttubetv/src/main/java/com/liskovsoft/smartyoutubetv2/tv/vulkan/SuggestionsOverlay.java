package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.app.Activity;
import android.util.Log;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewParent;

import androidx.leanback.widget.BaseCardView;

import com.liskovsoft.smartyoutubetv2.common.app.models.data.Video;
import com.liskovsoft.smartyoutubetv2.common.prefs.BlockedChannelData;
import com.liskovsoft.smartyoutubetv2.common.misc.MediaServiceManager;
import com.liskovsoft.smartyoutubetv2.tv.ui.playback.PlaybackFragment;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;

/** Los sugeridos del reproductor dibujados con Vulkan encima del video, en lugar de las filas de Leanback. */
public class SuggestionsOverlay {
    private final Activity mActivity;
    private final PlaybackFragment mPlayer;
    private final List<Video> mItems = new CopyOnWriteArrayList<>();
    private final List<List<Integer>> mRows = new ArrayList<>();
    private VulkanGridView mGrid;
    private String mVideoId;
    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private final Runnable mPrefetch = this::prefetchFocused;
    private int mBase;
    private int mGeneration;
    private boolean mOkDown;
    private boolean mLongPressed;
    private int mSwallowUp;

    public SuggestionsOverlay(Activity activity, PlaybackFragment player) {
        mActivity = activity;
        mPlayer = player;
    }

    /** true si la tecla la uso esta grilla. */
    public boolean dispatchKeyEvent(KeyEvent event) {
        int code = event.getKeyCode();
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        if (mGrid == null) {
            if (!down && code == mSwallowUp) {
                mSwallowUp = 0;
                return true;
            }
            // con el video limpio alcanza un toque; desde los controles, al bajar de la ultima fila de botones
            if (down && code == KeyEvent.KEYCODE_DPAD_DOWN && event.getRepeatCount() == 0
                    && (!mPlayer.isOverlayShown() || wouldEnterSuggestions()) && open()) {
                return true;
            }
            return false;
        }

        boolean ok = code == KeyEvent.KEYCODE_DPAD_CENTER || code == KeyEvent.KEYCODE_ENTER;
        boolean arrow = code >= KeyEvent.KEYCODE_DPAD_UP && code <= KeyEvent.KEYCODE_DPAD_RIGHT;
        if (code == KeyEvent.KEYCODE_BACK) {
            if (!down) {
                close();
            }
            return true;
        }
        if (arrow) {
            if (down) {
                int cursor = VulkanNative.nativeCursor();
                if (code == KeyEvent.KEYCODE_DPAD_UP && (cursor < 0 || (cursor >> 16) == 0)) {
                    mSwallowUp = code;
                    close();
                } else {
                    if (VulkanNative.nativeKey(code)) {
                        NavigationBlip.play();
                    }
                    loadMoreIfNeeded();
                    schedulePrefetch();
                }
            }
            return true;
        }
        if (ok) {
            if (down) {
                if (event.getRepeatCount() == 0) {
                    mOkDown = true;
                    mLongPressed = false;
                } else if (mOkDown && !mLongPressed && event.getEventTime() - event.getDownTime() >= 500) {
                    mLongPressed = true;
                    Video video = selected();
                    if (video != null) {
                        mPlayer.onVulkanClick(video, true);
                    }
                }
            } else {
                Video video = selected();
                if (mOkDown && !mLongPressed && video != null) {
                    close();
                    mPlayer.onVulkanClick(video, false);
                }
                mOkDown = false;
            }
            return true;
        }
        return false; // pausa, volumen, etc. siguen en el reproductor
    }

    public void refresh() {
        if (mGrid != null) {
            publish();
        }
    }

    /** Desde los controles: "abajo" iria a parar a una tarjeta de las filas de Leanback. */
    private boolean wouldEnterSuggestions() {
        View focused = mActivity.getCurrentFocus();
        if (!mPlayer.isOverlayShown() || focused == null || isCard(focused)) {
            return false;
        }
        View next = focused.focusSearch(View.FOCUS_DOWN);
        return next != null && isCard(next);
    }

    private static boolean isCard(View view) {
        if (view instanceof BaseCardView) {
            return true;
        }
        for (ViewParent parent = view.getParent(); parent != null; parent = parent.getParent()) {
            if (parent instanceof BaseCardView) {
                return true;
            }
        }
        return false;
    }

    private boolean open() {
        if (mPlayer.isSuggestionsEmpty()) {
            return false;
        }
        Video current = mPlayer.getVideo();
        String videoId = current != null ? current.videoId : null;
        if (mVideoId == null || !mVideoId.equals(videoId)) { // video nuevo: ids nuevos, foco al principio
            mVideoId = videoId;
            mItems.clear();
            mBase = ++mGeneration * 100_000;
        }
        mPlayer.showOverlay(false);
        NavigationBlip.load(mActivity);
        mGrid = new VulkanGridView(mActivity, 1, id -> {
            int i = id - mBase;
            return i >= 0 && i < mItems.size() ? mItems.get(i).getCardImageUrl() : null;
        });
        publish();
        mActivity.addContentView(mGrid, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        schedulePrefetch();
        return true;
    }

    private void close() {
        if (mGrid != null) {
            VulkanGridView grid = mGrid;
            ViewGroup parent = (ViewGroup) grid.getParent();
            mGrid = null;
            mOkDown = false;
            mHandler.removeCallbacks(mPrefetch);
            if (parent != null) {
                parent.removeView(grid);
            }
        }
    }

    private void publish() {
        List<List<Video>> videos = new ArrayList<>();
        List<String> names = mPlayer.getVulkanRowNames(videos);
        mRows.clear();
        StringBuilder text = new StringBuilder("W\t1\nB\t").append(mBase).append("\nM\tCargando...\n");
        for (int r = 0; r < videos.size(); r++) {
            String name = VulkanText.clean(names.get(r));
            text.append("R\t").append(name.isEmpty() ? "Más videos" : name).append('\n');
            List<Integer> ids = new ArrayList<>();
            for (Video video : videos.get(r)) {
                if (BlockedChannelData.instance(mActivity).containsChannel(video.getChannelIdOrName(), video.getAuthor())) {
                    continue;
                }
                int index = mItems.indexOf(video);
                if (index < 0) {
                    index = mItems.size();
                    mItems.add(video);
                }
                ids.add(index);
                text.append("V\t").append(mBase + index).append('\t').append(VulkanText.clean(video.getTitle()))
                        .append('\t').append(VulkanText.clean(video.getAuthor()))
                        .append('\t').append(VulkanText.clean(video.badge))
                        .append('\t').append(Math.round(Math.max(0, video.percentWatched))).append('\n');
            }
            mRows.add(ids);
        }
        Log.i("VKGRID", "sugeridos: " + videos.size() + " filas");
        mGrid.publish(text.toString());
    }

    private void schedulePrefetch() {
        mHandler.removeCallbacks(mPrefetch);
        mHandler.postDelayed(mPrefetch, 400); // solo si el foco se queda quieto
    }

    /** Pide los datos del video enfocado antes de que se pulse OK (como en la grilla de inicio). */
    private void prefetchFocused() {
        Video video = mGrid != null ? selected() : null;
        if (video != null && video.videoId != null && !video.isLive) {
            long start = SystemClock.elapsedRealtime();
            MediaServiceManager.instance().loadFormatInfo(video, info ->
                    Log.i("VKGRID", "sugerido adelantado en " + (SystemClock.elapsedRealtime() - start) + " ms"));
        }
    }

    private Video selected() {
        int cursor = VulkanNative.nativeCursor();
        if (cursor < 0 || (cursor >> 16) >= mRows.size() || (cursor & 0xFFFF) >= mRows.get(cursor >> 16).size()) {
            return null;
        }
        return mItems.get(mRows.get(cursor >> 16).get(cursor & 0xFFFF));
    }

    /** El mismo aviso que dan las filas de Leanback al llegar cerca del final. */
    private void loadMoreIfNeeded() {
        int cursor = VulkanNative.nativeCursor();
        if (cursor >= 0 && (cursor >> 16) < mRows.size() && (cursor & 0xFFFF) >= mRows.get(cursor >> 16).size() - 4) {
            Video video = selected();
            if (video != null) {
                mPlayer.onVulkanScrollEnd(video);
            }
        }
    }
}
