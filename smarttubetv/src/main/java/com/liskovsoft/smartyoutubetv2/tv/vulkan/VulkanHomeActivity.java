package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import android.app.AlertDialog;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.TextUtils;
import android.util.Log;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;


import com.liskovsoft.mediaserviceinterfaces.ContentService;
import com.liskovsoft.smartyoutubetv2.common.exoplayer.other.ExoPlayerInitializer;
import com.liskovsoft.mediaserviceinterfaces.data.MediaGroup;
import com.liskovsoft.mediaserviceinterfaces.data.MediaItem;
import com.liskovsoft.sharedutils.prefs.GlobalPreferences;
import com.liskovsoft.smartyoutubetv2.common.prefs.BlockedChannelData;
import com.liskovsoft.smartyoutubetv2.common.app.models.data.SettingsItem;
import com.liskovsoft.smartyoutubetv2.common.app.models.data.Video;
import com.liskovsoft.smartyoutubetv2.common.app.models.playback.service.VideoStateService;
import com.liskovsoft.smartyoutubetv2.common.app.presenters.AppDialogPresenter;
import com.liskovsoft.smartyoutubetv2.common.app.models.playback.ui.UiOptionItem;
import com.liskovsoft.smartyoutubetv2.common.misc.AppDataSourceManager;
import com.liskovsoft.smartyoutubetv2.common.app.presenters.PlaybackPresenter;
import com.liskovsoft.smartyoutubetv2.common.app.presenters.YTSignInPresenter;
import com.liskovsoft.smartyoutubetv2.common.app.presenters.dialogs.menu.VideoMenuPresenter;
import com.liskovsoft.smartyoutubetv2.common.app.views.ViewManager;
import com.liskovsoft.smartyoutubetv2.common.misc.MotherActivity;
import com.liskovsoft.youtubeapi.service.YouTubeServiceManager;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Set;
import java.util.concurrent.CopyOnWriteArrayList;

import io.reactivex.Observable;
import io.reactivex.android.schedulers.AndroidSchedulers;
import io.reactivex.disposables.CompositeDisposable;
import io.reactivex.disposables.Disposable;
import io.reactivex.schedulers.Schedulers;

/**
 * Experimento: la pantalla de inicio dibujada con Vulkan (ver vulkan-grid/), con los datos, las
 * miniaturas y el reproductor de siempre.
 */
public class VulkanHomeActivity extends MotherActivity {
    private static final String TAG = "VKGRID";
    // mismo orden que MENU en vulkan-grid/rust/src/data.rs
    private static final int SEARCH = 0;
    private static final int HOME = 1;
    private static final int MUSIC = 2;
    private static final int GAMING = 3;
    private static final int NEWS = 4;
    private static final int SPORTS = 5;
    private static final int SUBSCRIPTIONS = 6;
    private static final int HISTORY = 7;
    private static final int ACCOUNT = 8;
    private static final int SETTINGS = 9;
    private static final int GRID_COLUMNS = 4;

    /** Mismo orden que el indice global que usa el renderizador. Solo crece. */
    private final List<MediaItem> mItems = new CopyOnWriteArrayList<>();
    private final List<RowData> mRows = new ArrayList<>();
    private final CompositeDisposable mMore = new CompositeDisposable();
    private boolean mOkDown;
    private boolean mLongPressed;

    /** De donde sale una fila; las filas de una grilla comparten la misma. */
    private static final class Source {
        MediaGroup group;
        boolean loading;
        final Set<String> seen = new HashSet<>();

        Source(MediaGroup group) {
            this.group = group;
        }
    }

    private static final class RowData {
        final String title;
        final Source source;
        final List<Integer> ids = new ArrayList<>();

        RowData(String title, Source source) {
            this.title = title;
            this.source = source;
        }
    }
    private static final int MAX_LIST = 8;
    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private final Runnable mAskSuggestions = this::loadSuggestions;
    private final StringBuilder mQuery = new StringBuilder();
    private final List<String> mList = new ArrayList<>();
    private Disposable mSuggest;
    private boolean mSearching;
    private boolean mRecent;
    private String mMessage = "";
    private static final long PREFETCH_DELAY_MS = 800;
    private final Runnable mPrefetch = this::prefetchFocused;
    private Disposable mPrefetchRequest;
    private String mPrefetched;
    private boolean mResumed;
    private VulkanGridView mGrid;
    private Disposable mRequest;
    private int mSection = HOME;
    private String mTitle = "";
    private int mBase;
    private boolean mSigned;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        NavigationBlip.load(this);
        GlobalPreferences.instance(getApplicationContext()); // sesion e idioma
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        mGrid = new VulkanGridView(this, 0, id -> id < mItems.size() ? mItems.get(id).getCardImageUrl() : null);
        setContentView(mGrid);
        mSigned = isSigned();
        show(HOME, null);

    }

    private boolean isSigned() {
        return YouTubeServiceManager.instance().getSignInService().isSigned();
    }

    /** Cambia de seccion. mItems solo crece: los ids viejos nunca se reutilizan. */
    private void show(int section, String query) {
        if (mRequest != null) {
            mRequest.dispose();
        }
        mSection = section;
        mBase = mItems.size();
        mRows.clear();
        mMore.clear();
        String[] names = {"Buscar", "Inicio", "Música", "Juegos", "Noticias", "Deportes", "Suscripciones", "Historial"};
        mTitle = section == SEARCH ? "Búsqueda: " + query : names[section];
        publish("Cargando...");

        ContentService content = YouTubeServiceManager.instance().getContentService();
        switch (section) {
            case SEARCH:
                load(content.getSearchObserve(query), null);
                break;
            case MUSIC:
                load(content.getMusicObserve(), null);
                break;
            case GAMING:
                load(content.getGamingObserve(), null);
                break;
            case NEWS:
                load(content.getNewsObserve(), null);
                break;
            case SPORTS:
                load(content.getSportsObserve(), null);
                break;
            case SUBSCRIPTIONS:
            case HISTORY:
                if (!isSigned()) {
                    publish("Iniciá sesión desde \"Cuenta\" para ver esto");
                    break;
                }
                load((section == HISTORY ? content.getHistoryObserve() : content.getSubscriptionsObserve())
                        .map(group -> Collections.singletonList(group)), null);
                break;
            default:
                // sin sesion el inicio puede venir vacio: se prueban secciones publicas y al final una busqueda
                load(content.getHomeObserve(),
                        () -> load(Observable.concatDelayError(Arrays.asList(
                                        content.getMusicObserve(), content.getGamingObserve(),
                                        content.getNewsObserve(), content.getSportsObserve())),
                                () -> load(content.getSearchObserve("musica"), null)));
        }
    }

    private void load(Observable<List<MediaGroup>> source, Runnable ifEmpty) {
        mRequest = source.subscribeOn(Schedulers.io())
                .observeOn(AndroidSchedulers.mainThread())
                .subscribe(this::addGroups, e -> {
                    Log.e(TAG, "no se pudo cargar", e);
                    finished(ifEmpty);
                }, () -> finished(ifEmpty));
    }

    private void finished(Runnable ifEmpty) {
        Log.i(TAG, "carga completa, videos: " + (mItems.size() - mBase));
        if (mItems.size() > mBase) {
            return;
        }
        if (ifEmpty != null) {
            ifEmpty.run();
        } else {
            publish("No hay videos para mostrar");
        }
    }

    private boolean isGrid() {
        // listas largas de una sola fila (historial, suscripciones) se muestran como grilla
        return mSection == SUBSCRIPTIONS || mSection == HISTORY;
    }

    private void addGroups(List<MediaGroup> groups) {
        for (MediaGroup group : groups) {
            if (group != null && group.getMediaItems() != null) {
                Source source = new Source(group);
                append(source, group.getTitle(), group.getMediaItems());
            }
        }
        publish("Cargando...");
        schedulePrefetch();
    }

    private void schedulePrefetch() {
        mHandler.removeCallbacks(mPrefetch);
        mHandler.postDelayed(mPrefetch, PREFETCH_DELAY_MS);
    }

    /**
     * Pide por adelantado los datos de reproduccion del video enfocado: quedan en la cache del servicio
     * (guarda el ultimo) y al abrirlo no hay que esperarlos. La primera vez, ademas, hace ahi la
     * preparacion que YouTube pide una vez por sesion. No cuenta como visto.
     */
    private void prefetchFocused() {
        int cursor = VulkanNative.nativeCursor();
        if (!mResumed || mSearching || cursor < 0 || (cursor >> 16) >= mRows.size()) {
            return;
        }
        MediaItem item = mItems.get(mRows.get(cursor >> 16).ids.get(cursor & 0xFFFF));
        String videoId = item.getVideoId();
        if (videoId.equals(mPrefetched)) {
            return;
        }
        if (mPrefetchRequest != null && !mPrefetchRequest.isDisposed()) {
            schedulePrefetch(); // de a uno: se vuelve a mirar cuando termine el anterior
            return;
        }
        long start = SystemClock.elapsedRealtime();
        mPrefetchRequest = YouTubeServiceManager.instance().getMediaItemService().getFormatInfoObserve(videoId)
                .subscribeOn(Schedulers.io())
                .observeOn(AndroidSchedulers.mainThread())
                .subscribe(info -> {
                    mPrefetched = videoId;
                    Log.i(TAG, "adelantado en " + (SystemClock.elapsedRealtime() - start) + " ms");
                }, e -> Log.e(TAG, "no se pudo adelantar", e),
                        () -> mPrefetchRequest.dispose());
    }

    /** Agrega videos a la ultima fila de esa fuente, o crea las filas que hagan falta. */
    private void append(Source source, String title, List<MediaItem> items) {
        RowData row = null;
        for (RowData candidate : mRows) {
            if (candidate.source == source) {
                row = candidate;
            }
        }
        for (MediaItem item : items) {
            if (item.getVideoId() == null || !source.seen.add(item.getVideoId())) {
                continue;
            }
            if (row == null || (isGrid() && row.ids.size() >= GRID_COLUMNS)) {
                row = new RowData(row == null ? title : "", source);
                mRows.add(row);
            }
            row.ids.add(mItems.size());
            mItems.add(item);
        }
    }

    /** Pide la pagina siguiente cuando el foco se acerca al final. */
    private void loadMoreIfNeeded() {
        int cursor = VulkanNative.nativeCursor();
        if (cursor < 0 || (cursor >> 16) >= mRows.size()) {
            return;
        }
        int r = cursor >> 16;
        RowData row = mRows.get(r);
        boolean nearEnd = isGrid() ? r >= mRows.size() - 3 : (cursor & 0xFFFF) >= row.ids.size() - 5;
        Source source = row.source;
        if (!nearEnd || source.loading || source.group.getNextPageKey() == null) {
            return;
        }
        source.loading = true;
        mMore.add(YouTubeServiceManager.instance().getContentService().continueGroupObserve(source.group)
                .subscribeOn(Schedulers.io())
                .observeOn(AndroidSchedulers.mainThread())
                .subscribe(next -> {
                    source.group = next;
                    if (next.getMediaItems() != null) {
                        int before = mItems.size();
                        append(source, next.getTitle(), next.getMediaItems());
                        Log.i(TAG, "cargados " + (mItems.size() - before) + " videos mas");
                        publish("");
                    }
                    source.loading = false;
                }, e -> {
                    source.loading = false; // se vuelve a intentar con la proxima tecla
                    Log.e(TAG, "no se pudo cargar mas", e);
                }));
    }

    private void publish(String message) {
        mMessage = message;
        // los canales bloqueados (desde el menu o desde Ajustes) no se muestran
        removeItems(item -> isBlocked(Video.from(item)));
        StringBuilder text = new StringBuilder();
        text.append("W\t0\nS\t").append(mSection).append('\t').append(VulkanText.clean(mTitle))
                .append("\nB\t").append(mBase).append("\nM\t").append(message).append('\n');
        for (RowData row : mRows) {
            text.append("R\t").append(VulkanText.clean(row.title)).append('\n');
            for (int id : row.ids) {
                MediaItem item = mItems.get(id);
                text.append("V\t").append(id).append('\t').append(VulkanText.clean(item.getTitle()))
                        .append('\t').append(VulkanText.clean(Video.from(item).getAuthor()))
                        .append('\t').append(VulkanText.clean(item.getBadgeText()))
                        .append('\t').append(watched(item)).append('\n');
            }
        }
        if (mSearching) {
            text.append("Q\t").append(VulkanText.clean(mQuery)).append('\n');
            for (String entry : mList) {
                text.append("K\t").append(mRecent ? 1 : 0).append('\t').append(VulkanText.clean(entry)).append('\n');
            }
        }
        mGrid.publish(text.toString());
    }

    private boolean isBlocked(Video video) {
        return BlockedChannelData.instance(this).containsChannel(video.getChannelIdOrName(), video.getAuthor());
    }

    /** Porcentaje visto: lo que dice YouTube, pisado por la posicion guardada en esta caja. */
    private int watched(MediaItem item) {
        Video video = Video.from(item);
        video.sync(VideoStateService.instance(this).getByVideoId(item.getVideoId()));
        float percent = video.percentWatched;
        return percent > 0 && percent < 1 ? 1 : Math.round(Math.max(0, Math.min(100, percent)));
    }

    /** Los ajustes de siempre de SmartTube, en una lista. */
    private void showSettings() {
        AppDialogPresenter dialog = AppDialogPresenter.instance(this);
        for (SettingsItem item : AppDataSourceManager.instance().getSettingItems(this)) {
            dialog.appendSingleButton(UiOptionItem.from(item.title, option -> item.onClick.run()));
        }
        dialog.showDialog("Ajustes");
    }

    private void openSearch() {
        mSearching = true;
        mQuery.setLength(0);
        queryChanged();
    }

    private void closeSearch() {
        mSearching = false;
        mHandler.removeCallbacks(mAskSuggestions);
        if (mSuggest != null) {
            mSuggest.dispose();
        }
        publish(mMessage);
    }

    private void submit(String query) {
        query = query.trim();
        if (query.isEmpty()) {
            return;
        }
        List<String> recent = recentSearches();
        recent.remove(query);
        recent.add(0, query);
        getSharedPreferences("vulkan_search", MODE_PRIVATE).edit()
                .putString("recent", TextUtils.join("\n", recent.subList(0, Math.min(MAX_LIST, recent.size()))))
                .apply();
        closeSearch();
        show(SEARCH, query);
    }

    private List<String> recentSearches() {
        String saved = getSharedPreferences("vulkan_search", MODE_PRIVATE).getString("recent", "");
        return saved.isEmpty() ? new ArrayList<>() : new ArrayList<>(Arrays.asList(saved.split("\n")));
    }

    /** Con el campo vacio se muestran las busquedas recientes; si no, lo que sugiere YouTube. */
    private void queryChanged() {
        mHandler.removeCallbacks(mAskSuggestions);
        if (mSuggest != null) {
            mSuggest.dispose();
        }
        if (mQuery.length() == 0) {
            mRecent = true;
            mList.clear();
            mList.addAll(recentSearches());
        } else {
            mHandler.postDelayed(mAskSuggestions, 250);
        }
        publish(mMessage);
    }

    private void loadSuggestions() {
        mSuggest = YouTubeServiceManager.instance().getContentService().getSearchTagsObserve(mQuery.toString())
                .subscribeOn(Schedulers.io())
                .observeOn(AndroidSchedulers.mainThread())
                .subscribe(tags -> {
                    mRecent = false;
                    mList.clear();
                    mList.addAll(tags.subList(0, Math.min(MAX_LIST, tags.size())));
                    publish(mMessage);
                }, e -> Log.e(TAG, "no hubo sugerencias", e));
    }

    private void onSearchKey(int id) {
        if (id <= -100_000) {
            int i = -id - 100_000;
            if (i < mList.size()) {
                submit(mList.get(i));
            }
            return;
        }
        if (id <= -1000) {
            mQuery.append((char) (-id - 1000));
        } else if (id == -20) {
            mQuery.append(' ');
        } else if (id == -21) {
            mQuery.setLength(Math.max(0, mQuery.length() - 1));
        } else if (id == -22) {
            mQuery.setLength(0);
        } else if (id == -23) {
            askSearch(); // teclado del sistema, que tiene microfono
            return;
        } else if (id == -24) {
            submit(mQuery.toString());
            return;
        } else {
            return;
        }
        queryChanged();
    }

    private void askSearch() {
        EditText input = new EditText(this);
        input.setSingleLine(true);
        input.setImeOptions(EditorInfo.IME_ACTION_SEARCH);
        AlertDialog dialog = new AlertDialog.Builder(this, android.R.style.Theme_DeviceDefault_Dialog_Alert)
                .setTitle("Buscar en YouTube")
                .setView(input)
                .create();
        input.setOnEditorActionListener((view, action, event) -> {
            if (event != null && event.getAction() != KeyEvent.ACTION_DOWN) {
                return true;
            }
            String query = input.getText().toString().trim();
            if (!query.isEmpty()) {
                dialog.dismiss();
                submit(query);
            }
            return true;
        });
        dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
        dialog.show();
        input.requestFocus();
    }

    @Override
    protected void onResume() {
        super.onResume();
        mResumed = true;
        // tras un video de 24 o 25 cuadros la caja Challenger se queda lenta hasta que se reproduce otra cosa
        float fps = ExoPlayerInitializer.sLastVideoFps;
        if (fps > 23 && fps < 26) {
            mHandler.postDelayed(() -> {
                if (mResumed) {
                    ExoPlayerInitializer.sLastVideoFps = 0;
                    RateReset.play(this);
                }
            }, 500);
        }
        mPrefetched = null; // la cache pudo quedar con otro video
        schedulePrefetch();
        ViewManager.instance(this).addTop(this); // para volver aca al salir del reproductor
        if (mSigned != isSigned()) {
            mSigned = !mSigned;
            show(HOME, null);
        } else if (!mRows.isEmpty()) {
            publish(""); // actualiza las barras de "ya visto" al volver del reproductor
        }
    }

    @Override
    protected void onPause() {
        mResumed = false;
        mHandler.removeCallbacks(mPrefetch);
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (mRequest != null) {
            mRequest.dispose();
        }
        mMore.clear();
        if (mPrefetchRequest != null) {
            mPrefetchRequest.dispose();
        }
        mHandler.removeCallbacks(mAskSuggestions);
        if (mSuggest != null) {
            mSuggest.dispose();
        }
        super.onDestroy();
    }

    // onKeyDown/onKeyUp y no dispatchKeyEvent: MotherActivity usa este ultimo para reiniciar el atenuado
    @Override
    public boolean onKeyDown(int code, KeyEvent event) {
        if (code >= KeyEvent.KEYCODE_DPAD_UP && code <= KeyEvent.KEYCODE_DPAD_RIGHT) {
            if (VulkanNative.nativeKey(code)) {
                NavigationBlip.play();
            }
            loadMoreIfNeeded();
            schedulePrefetch();
            return true;
        }
        if (!isOk(code)) {
            return super.onKeyDown(code, event);
        }
        if (event.getRepeatCount() == 0) {
            mOkDown = true;
            mLongPressed = false;
        } else if (mOkDown && !mLongPressed && (event.isLongPress() || event.getEventTime() - event.getDownTime() >= 500)) {
            mLongPressed = showVideoMenu();
        }
        return true;
    }

    @Override
    public boolean onKeyUp(int code, KeyEvent event) {
        if (!isOk(code)) {
            return super.onKeyUp(code, event);
        }
        boolean click = mOkDown && !mLongPressed;
        mOkDown = false;
        if (click) {
            onOk();
        }
        return true;
    }

    /** El menu de video de SmartTube (suscribirse, ver mas tarde, no me interesa...). */
    private boolean showVideoMenu() {
        int cursor = VulkanNative.nativeCursor();
        if (cursor < 0 || (cursor >> 16) >= mRows.size()) {
            return false;
        }
        int id = mRows.get(cursor >> 16).ids.get(cursor & 0xFFFF);
        VideoMenuPresenter.instance(this).showMenu(Video.from(mItems.get(id)), this::onVideoMenuAction);
        return true;
    }

    /** Lo que el menu quita de su lista (no me interesa, bloquear, borrar del historial...) sale tambien de aca. */
    private void onVideoMenuAction(Video video, int action) {
        boolean wholeChannel = action == VideoMenuPresenter.VideoMenuCallback.ACTION_REMOVE_AUTHOR
                || (action == VideoMenuPresenter.VideoMenuCallback.ACTION_UNSUBSCRIBE && mSection == SUBSCRIPTIONS);
        if (!wholeChannel && action != VideoMenuPresenter.VideoMenuCallback.ACTION_REMOVE
                && action != VideoMenuPresenter.VideoMenuCallback.ACTION_REMOVE_FROM_PLAYLIST) {
            return;
        }
        removeItems(item -> {
            Video other = Video.from(item);
            return wholeChannel ? TextUtils.equals(video.getAuthor(), other.getAuthor())
                    : TextUtils.equals(video.videoId, other.videoId);
        });
        publish(mMessage);
        schedulePrefetch();
    }

    private interface Removal {
        boolean matches(MediaItem item);
    }

    private void removeItems(Removal removal) {
        for (Iterator<RowData> rows = mRows.iterator(); rows.hasNext(); ) {
            RowData row = rows.next();
            for (Iterator<Integer> ids = row.ids.iterator(); ids.hasNext(); ) {
                if (removal.matches(mItems.get(ids.next()))) {
                    ids.remove();
                }
            }
            if (row.ids.isEmpty()) {
                rows.remove();
            }
        }
    }

    private void onOk() {
        int id = VulkanNative.nativeOk();
        if (mSearching) {
            onSearchKey(id);
        } else if (id >= 0 && id < mItems.size()) {
            PlaybackPresenter.instance(this).openVideo(Video.from(mItems.get(id)));
        } else if (id <= -2) {
            int option = -2 - id;
            if (option == SEARCH) {
                openSearch();
            } else if (option == SETTINGS) {
                showSettings();
            } else if (option == ACCOUNT) {
                YTSignInPresenter.instance(this).start();
            } else {
                show(option, null);
            }
        }
    }

    private static boolean isOk(int code) {
        return code == KeyEvent.KEYCODE_DPAD_CENTER || code == KeyEvent.KEYCODE_ENTER;
    }

    @Override
    public void onBackPressed() {
        if (mSearching) {
            closeSearch();
            return;
        }
        if (VulkanNative.nativeBack()) {
            return;
        }
        if (mSection != HOME) {
            show(HOME, null);
        } else {
            super.onBackPressed();
        }
    }
}
