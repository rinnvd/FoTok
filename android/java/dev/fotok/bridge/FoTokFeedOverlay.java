package dev.fotok.bridge;

import android.content.Context;
import android.content.SharedPreferences;
import android.view.View;
import android.view.ViewTreeObserver;
import java.lang.ref.WeakReference;
import java.util.ArrayList;
import java.util.WeakHashMap;

/** Hides parts of the feed overlay when their FoTok switches are on. */
public final class FoTokFeedOverlay
    implements SharedPreferences.OnSharedPreferenceChangeListener {
  private static final String PREFS = "fotok";
  private static final String ENABLED = "fotok.enabled";
  private static final String HIDE_BUTTONS = "fotok.feed.hide_buttons";
  private static final String HIDE_MUSIC = "fotok.feed.hide_music";
  private static final String HIDE_CAPTION = "fotok.feed.hide_caption";
  private static final String BUTTONS = "buttons";
  private static final String MUSIC = "music";
  private static final String CAPTION = "caption";
  private static final FoTokFeedOverlay INSTANCE = new FoTokFeedOverlay();
  private static final WeakHashMap<View, String> PARTS = new WeakHashMap<>();
  private static final WeakHashMap<View, Boolean> OURS = new WeakHashMap<>();
  private static final WeakHashMap<View, PreDraw> LISTENERS = new WeakHashMap<>();
  private static SharedPreferences prefs;
  private static boolean enabled;
  private static boolean buttons;
  private static boolean music;
  private static boolean caption;

  private FoTokFeedOverlay() {}

  public static void bind(View view, String kind) {
    if (view == null || kind == null) {
      return;
    }
    if (!BUTTONS.equals(kind) && !MUSIC.equals(kind) && !CAPTION.equals(kind)) {
      return;
    }
    ensurePrefs(view);
    PARTS.put(view, kind);
    if (anyWanted()) {
      attach(view);
    }
    enforce(view);
  }

  private static void ensurePrefs(View view) {
    if (prefs != null) {
      return;
    }
    Context context = view.getContext();
    if (context == null) {
      return;
    }
    Context app = context.getApplicationContext();
    Context owner = app != null ? app : context;
    prefs = owner.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    prefs.registerOnSharedPreferenceChangeListener(INSTANCE);
    load();
  }

  private static synchronized void load() {
    SharedPreferences current = prefs;
    if (current == null) {
      return;
    }
    enabled = current.getBoolean(ENABLED, true);
    buttons = enabled && current.getBoolean(HIDE_BUTTONS, false);
    music = enabled && current.getBoolean(HIDE_MUSIC, false);
    caption = enabled && current.getBoolean(HIDE_CAPTION, false);
  }

  @Override
  public void onSharedPreferenceChanged(SharedPreferences shared, String key) {
    if (key != null
        && !ENABLED.equals(key)
        && !HIDE_BUTTONS.equals(key)
        && !HIDE_MUSIC.equals(key)
        && !HIDE_CAPTION.equals(key)) {
      return;
    }
    load();
    refresh();
  }

  private static void refresh() {
    boolean active = anyWanted();
    ArrayList<View> views = new ArrayList<>(PARTS.keySet());
    for (View view : views) {
      if (view == null) {
        continue;
      }
      if (active) {
        attach(view);
      } else {
        detach(view);
      }
      enforce(view);
    }
  }

  private static void attach(View view) {
    if (LISTENERS.containsKey(view)) {
      return;
    }
    PreDraw listener = new PreDraw(view);
    LISTENERS.put(view, listener);
    view.getViewTreeObserver().addOnPreDrawListener(listener);
  }

  private static void detach(View view) {
    PreDraw listener = LISTENERS.remove(view);
    if (listener == null) {
      return;
    }
    ViewTreeObserver observer = view.getViewTreeObserver();
    if (observer.isAlive()) {
      observer.removeOnPreDrawListener(listener);
    }
  }

  private static boolean anyWanted() {
    return buttons || music || caption;
  }

  private static boolean wanted(String kind) {
    if (BUTTONS.equals(kind)) {
      return buttons;
    }
    if (MUSIC.equals(kind)) {
      return music;
    }
    return caption;
  }

  private static boolean enforce(View view) {
    String kind = PARTS.get(view);
    if (kind == null) {
      return false;
    }
    if (wanted(kind)) {
      if (view.getVisibility() == View.VISIBLE) {
        OURS.put(view, Boolean.TRUE);
        view.setVisibility(View.INVISIBLE);
        return true;
      }
      return false;
    }
    if (OURS.containsKey(view)) {
      OURS.remove(view);
      if (view.getVisibility() == View.INVISIBLE) {
        view.setVisibility(View.VISIBLE);
      }
    }
    return false;
  }

  private static final class PreDraw implements ViewTreeObserver.OnPreDrawListener {
    private final WeakReference<View> view;

    PreDraw(View view) {
      this.view = new WeakReference<>(view);
    }

    @Override
    public boolean onPreDraw() {
      View current = view.get();
      if (current == null) {
        return true;
      }
      return !enforce(current);
    }
  }
}
