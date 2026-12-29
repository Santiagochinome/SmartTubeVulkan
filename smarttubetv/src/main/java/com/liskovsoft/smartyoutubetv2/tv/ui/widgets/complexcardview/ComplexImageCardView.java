package com.liskovsoft.smartyoutubetv2.tv.ui.widgets.complexcardview;

import android.content.Context;
import android.graphics.drawable.Drawable;
import android.os.Handler;
import android.os.Looper;
import android.util.AttributeSet;
import android.widget.ImageView;
import android.widget.ImageView.ScaleType;
import android.widget.TextView;
import androidx.leanback.widget.ImageCardView;

import com.liskovsoft.smartyoutubetv2.common.app.models.data.Video;
import com.liskovsoft.smartyoutubetv2.tv.R;
import com.liskovsoft.smartyoutubetv2.tv.util.ViewUtil;

public class ComplexImageCardView extends ImageCardView {
    private ComplexImageView mComplexImageView;
    private Handler mHandler;
    private boolean mIsCardTextAutoScrollEnabled;
    private boolean mIsBadgeEnabled;
    private boolean mIsChannelNameEnabled = true;
    // Child views looked up once here instead of via repeated findViewById() on every focus
    // change (setSelected() fires very often during fast d-pad navigation, and findViewById()
    // walks the whole view tree each time — measured as the dominant frame-time cost on weak
    // Android TV hardware, see PROGRESO.md "optimizaci\u00f3n de navegaci\u00f3n").
    private TextView mTitleTextView;
    private TextView mContentTextView;
    private TextView mChannelNameTextView;
    private ImageView mChannelThumbnailView;
    // Aero Glass only: pre-resolved translucent panel Drawables (see setInfoAreaBackgrounds()),
    // null for every other scheme.
    private Drawable mInfoBackgroundDefault;
    private Drawable mInfoBackgroundSelected;

    public ComplexImageCardView(Context context) {
        super(context);

        init();
    }

    public ComplexImageCardView(Context context, AttributeSet attrs) {
        super(context, attrs);

        init();
    }

    public ComplexImageCardView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);

        init();
    }

    private void init() {
        mComplexImageView = findViewById(R.id.main_image_wrapper);
        mHandler = new Handler(Looper.getMainLooper());
        mTitleTextView = findViewById(R.id.title_text);
        mContentTextView = findViewById(R.id.content_text);
        mChannelNameTextView = findViewById(R.id.channel_name_text);
        mChannelThumbnailView = findViewById(R.id.channel_thumbnail);
    }

    private void enableTitleAnimation(boolean enable) {
        enableTextAnimation(mTitleTextView, enable);
    }

    private void enableContentAnimation(boolean enable) {
        enableTextAnimation(mContentTextView, enable);
    }

    private void enableTextAnimation(TextView view, boolean enable) {
        if (view == null) {
            return;
        }

        if (enable) {
            Runnable enableMarquee = () -> ViewUtil.enableMarquee(view);

            mHandler.postDelayed(enableMarquee, 1_000);

            view.setTag(enableMarquee);
        } else {
            if (view.getTag() instanceof Runnable) {
                mHandler.removeCallbacks((Runnable) view.getTag());
                view.setTag(null);
            }

            ViewUtil.disableMarquee(view);
        }
    }

    /**
     * Sets the badge text.
     */
    public void setBadgeText(String text) {
        if (mIsBadgeEnabled) {
            mComplexImageView.setBadgeText(text);
        }
    }

    public void setBadgeColor(int color) {
        mComplexImageView.setBadgeColor(color);
    }

    public void clearBadgeTint() {
        mComplexImageView.clearBadgeTint();
    }

    /**
     * Sets the progress.
     */
    public void setProgress(int percent) {
        mComplexImageView.setProgress(percent);
    }

    @Override
    public void setSelected(boolean selected) {
        super.setSelected(selected);

        if (mIsCardTextAutoScrollEnabled) {
            enableTitleAnimation(selected);
            enableContentAnimation(selected);
        }

        enableVideoPreview(selected);

        if (selected) {
            NavigationSoundPlayer.playOnFocus(getContext());
        }
    }

    @Override
    public boolean performClick() {
        mComplexImageView.stopPlayback(true);

        return super.performClick();
    }

    @Override
    public boolean performLongClick() {
        mComplexImageView.stopPlayback(true);

        return super.performLongClick();
    }

    private void enableVideoPreview(boolean selected) {
        if (selected) {
            mComplexImageView.startPlayback();
        } else {
            mComplexImageView.stopPlayback();
        }
    }

    public void setPreview(Video video) {
        mComplexImageView.setPreview(video);
    }

    public void setMute(boolean muted) {
        mComplexImageView.setMute(muted);
    }

    public void setTitleLinesNum(int lines) {
        if (mTitleTextView == null || lines <= 0) {
            return;
        }

        // maxLines only (not setLines): setLines also forces minLines, which reserves the
        // full N-line height even when the actual title is short enough to fit on one line,
        // leaving dead blank space under it.
        mTitleTextView.setMaxLines(lines);
    }

    public void setContentLinesNum(int lines) {
        if (mContentTextView == null || lines <= 0) {
            return;
        }

        mContentTextView.setMaxLines(lines);
    }

    /**
     * Sets the title text color without a findViewById() lookup.
     */
    public void setTitleTextColor(int color) {
        if (mTitleTextView != null) {
            mTitleTextView.setTextColor(color);
        }
    }

    /**
     * Sets the content/subtitle text color without a findViewById() lookup.
     */
    public void setContentTextColor(int color) {
        if (mContentTextView != null) {
            mContentTextView.setTextColor(color);
        }
    }

    /**
     * Aero Glass only: stores the two translucent info-panel Drawables resolved once per card
     * (see VideoCardPresenter.onCreateViewHolder), so later selection changes just swap between
     * them instead of inflating a fresh Drawable via ContextCompat.getDrawable() every time.
     */
    public void setInfoAreaBackgrounds(Drawable defaultBackground, Drawable selectedBackground) {
        mInfoBackgroundDefault = defaultBackground;
        mInfoBackgroundSelected = selectedBackground;
    }

    public Drawable getInfoBackgroundDefault() {
        return mInfoBackgroundDefault;
    }

    public Drawable getInfoBackgroundSelected() {
        return mInfoBackgroundSelected;
    }

    public void enableBadge(boolean enabled) {
        mIsBadgeEnabled = enabled;
    }

    public void enableTextAutoScroll(boolean enabled) {
        mIsCardTextAutoScrollEnabled = enabled;
    }

    public void setTextScrollSpeed(float speed) {
        ViewUtil.setTextScrollSpeed(mTitleTextView, speed);
        ViewUtil.setTextScrollSpeed(mContentTextView, speed);
    }

    public void enableTitle(boolean enabled) {
        ViewUtil.enableView(mTitleTextView, enabled);
    }

    public void enableContent(boolean enabled) {
        ViewUtil.enableView(mContentTextView, enabled);
        // Channel name/avatar are part of the same info block (e.g. disabled together on tiny cards).
        ViewUtil.enableView(mChannelNameTextView, enabled);
        mIsChannelNameEnabled = enabled;
    }

    /**
     * Hides the content/channel-name line entirely when empty, instead of leaving it visible
     * with no text: stock ImageCardView.setContentText() only ever changes the text, never the
     * view's visibility, so an empty value would otherwise still reserve its line's blank
     * vertical space on every card.
     */
    @Override
    public void setContentText(CharSequence text) {
        super.setContentText(text);

        if (mContentTextView != null) {
            mContentTextView.setVisibility(text == null || text.length() == 0 ? GONE : VISIBLE);
        }
    }

    /**
     * Sets the text of the channel name line, or hides it when text is null/empty.
     */
    public void setChannelNameText(CharSequence text) {
        if (mChannelNameTextView == null) {
            return;
        }

        if (!mIsChannelNameEnabled || text == null || text.length() == 0) {
            mChannelNameTextView.setVisibility(GONE);
        } else {
            mChannelNameTextView.setVisibility(VISIBLE);
            mChannelNameTextView.setText(text);
        }
    }

    /**
     * Returns the small circular channel avatar shown next to the channel name, or null if the layout doesn't have one.
     */
    public ImageView getChannelThumbnailView() {
        return mChannelThumbnailView;
    }

    /**
     * Enables or disables adjustment of view bounds on the main image.
     */
    @Override
    public void setMainImageAdjustViewBounds(boolean adjustViewBounds) {
        super.setMainImageAdjustViewBounds(adjustViewBounds);
        mComplexImageView.setMainImageAdjustViewBounds(adjustViewBounds);
    }

    /**
     * Sets the ScaleType of the main image.
     */
    @Override
    public void setMainImageScaleType(ScaleType scaleType) {
        super.setMainImageScaleType(scaleType);
        mComplexImageView.setMainImageScaleType(scaleType);
    }

    /**
     * Sets the layout dimensions of the ImageView.
     */
    @Override
    public void setMainImageDimensions(int width, int height) {
        super.setMainImageDimensions(width, height);
        mComplexImageView.setMainImageDimensions(width, height);
    }
}
