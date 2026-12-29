package com.liskovsoft.smartyoutubetv2.tv.ui.search.tags;

import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import com.liskovsoft.smartyoutubetv2.tv.R;
import com.liskovsoft.smartyoutubetv2.tv.ui.common.LeanbackActivity;

public class SearchTagsActivity extends LeanbackActivity {
    private SearchTagsFragment mFragment;
    private boolean mDownPressed;

    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.fragment_search_tags);
        mFragment = (SearchTagsFragment) getSupportFragmentManager()
                .findFragmentById(R.id.search_tags_fragment);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        // If there are no results found and there's nowhere else to go (e.g. the keyboard's
        // leftmost column), press the left key to reselect the microphone. MOD: this used to
        // fire unconditionally whenever there were no results, hijacking ordinary left
        // navigation inside the on-screen keyboard grid (e.g. pressing left on "C" jumped
        // straight back to the search bar instead of to "B").
        if (keyCode == KeyEvent.KEYCODE_DPAD_LEFT && !mFragment.hasResults()) {
            View focused = getCurrentFocus();
            if (focused == null || focused.focusSearch(View.FOCUS_LEFT) == null) {
                mFragment.focusOnSearchField();
                return true;
            }
        }
        // MOD: the search bar/keyboard are now hidden as soon as focus moves into the
        // results grid (see SearchSupportFragment.updateSearchBarVisibility()), not just
        // when a later row gets selected — so going back up from the topmost results row
        // needs an explicit way back, since the search bar is GONE (unfocusable) until
        // focusOnSearchField() shows it again.
        if (keyCode == KeyEvent.KEYCODE_DPAD_UP) {
            View focused = getCurrentFocus();
            // MOD: Leanback's grid returns the SAME view from focusSearch(UP) once it's at
            // the top and can't scroll further (its own "nothing above" signal), instead of
            // null like a plain view would — so both must be treated as "nowhere to go".
            View next = focused != null ? focused.focusSearch(View.FOCUS_UP) : null;
            if (focused != null && (next == null || next == focused)) {
                mFragment.focusOnSearchField();
                return true;
            }
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public void finishReally() {
        super.finishReally();

        mFragment.onFinish();
    }
}
