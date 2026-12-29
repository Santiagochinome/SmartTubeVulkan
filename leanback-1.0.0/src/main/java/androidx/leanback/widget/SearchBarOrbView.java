/*
 * MOD: wide pill-shaped variant of SearchOrbView (icon + static label) used
 * for the home screen's "Search" affordance, to resemble the official
 * YouTube for TV search bar instead of a plain round orb.
 *
 * Must live in this package to override the package-private
 * getLayoutResourceId() hook that SearchOrbView's constructor calls.
 */
package androidx.leanback.widget;

import android.content.Context;
import android.util.AttributeSet;

import androidx.leanback.R;

public class SearchBarOrbView extends SearchOrbView {
    public SearchBarOrbView(Context context) {
        super(context);
    }

    public SearchBarOrbView(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public SearchBarOrbView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
    }

    @Override
    int getLayoutResourceId() {
        return R.layout.lb_search_bar_orb;
    }
}
