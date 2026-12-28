use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).expect("read project file")
}

#[test]
fn amoled_and_feed_overlay_strings_are_localized() {
    let root = project_root();
    let source: Value = serde_json::from_str(&read(root.join("locales/source.json"))).unwrap();
    let english: Value = serde_json::from_str(&read(root.join("locales/en.json"))).unwrap();
    let indonesian: Value = serde_json::from_str(&read(root.join("locales/id.json"))).unwrap();
    let catalog: Value = serde_json::from_str(&read(root.join("locales/catalog.json"))).unwrap();
    let source_map = source["translations"].as_object().unwrap();
    let english_map = english["translations"].as_object().unwrap();
    let indonesian_map = indonesian["translations"].as_object().unwrap();
    let russian_ids = catalog["russian_source"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect::<Vec<_>>();
    let ui = read(root.join("android/smali/dev/fotok/bridge/settings/FoTokSectionUi.smali"));
    let language = read(root.join("android/java/dev/fotok/bridge/FoTokLanguage.java"));

    for id in [
        "appearance.amoled.title",
        "appearance.amoled.description",
        "feed.hide_buttons.title",
        "feed.hide_buttons.description",
        "feed.hide_music.title",
        "feed.hide_music.description",
        "feed.hide_caption.title",
        "feed.hide_caption.description",
    ] {
        assert!(russian_ids.contains(&id), "catalog missing {id}");
        let ru = source_map
            .get(id)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("source missing {id}"));
        let en = english_map
            .get(id)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("en missing {id}"));
        let idn = indonesian_map
            .get(id)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("id missing {id}"));
        assert!(
            ui.contains(ru),
            "section UI missing Russian string for {id}"
        );
        assert!(
            language.contains(en) && language.contains(idn),
            "FoTokLanguage.java missing translation for {id}"
        );
    }
}

#[test]
fn feed_overlay_bridge_keeps_java_and_smali_in_sync() {
    let root = project_root();
    let java = read(root.join("android/java/dev/fotok/bridge/FoTokFeedOverlay.java"));
    let smali = read(root.join("android/smali/dev/fotok/bridge/feed/FoTokFeedOverlay.smali"));
    let predraw =
        read(root.join("android/smali/dev/fotok/bridge/feed/FoTokFeedOverlay$PreDraw.smali"));
    assert!(java.contains("public static void bind(View view, String kind)"));
    assert!(java.contains("implements SharedPreferences.OnSharedPreferenceChangeListener"));
    assert!(java.contains("private static boolean anyWanted()"));
    assert!(java.contains("private static void attach(View view)"));
    assert!(java.contains("private static void detach(View view)"));
    assert!(java.contains("if (anyWanted())"));
    assert!(!java.contains("addOnPreDrawListener(new PreDraw(view))"));
    assert!(smali.contains(".method public static bind(Landroid/view/View;Ljava/lang/String;)V"));
    assert!(smali.contains("Landroid/content/SharedPreferences$OnSharedPreferenceChangeListener;"));
    assert!(smali.contains("FoTokFeedOverlay;->attach(Landroid/view/View;)V"));
    assert!(smali.contains("FoTokFeedOverlay;->detach(Landroid/view/View;)V"));
    assert!(predraw.contains("Landroid/view/ViewTreeObserver$OnPreDrawListener;"));
    assert!(predraw.contains(".method public onPreDraw()Z"));
    for key in [
        "fotok.feed.hide_buttons",
        "fotok.feed.hide_music",
        "fotok.feed.hide_caption",
    ] {
        assert!(java.contains(key), "Java overlay missing {key}");
        assert!(smali.contains(key), "smali overlay missing {key}");
    }
    let catalog = read(root.join("src/bin/fotok/smali_patcher/bridge/catalog.rs"));
    assert!(catalog.contains("(\"FoTokFeedOverlay.smali\", FOTOK_FEED_OVERLAY_SMALI)"));
    assert!(catalog.contains("\"FoTokFeedOverlay$PreDraw.smali\""));
    assert!(catalog.contains("FOTOK_FEED_OVERLAY_PREDRAW_SMALI,"));
}

#[test]
fn amoled_bridge_remaps_dark_surfaces_and_tracks_dark_mode() {
    let root = project_root();
    let dynamic = read(
        root.join("android/smali/dev/fotok/bridge/appearance/colors/FoTokDynamicColors.smali"),
    );
    let amoled =
        read(root.join("android/smali/dev/fotok/bridge/appearance/colors/FoTokAmoled.smali"));
    let init_provider =
        read(root.join("android/smali/dev/fotok/bridge/startup/FoTokInitProvider.smali"));
    assert!(dynamic.contains(".field public static volatile amoled:Z"));
    assert!(dynamic.contains(".method private static amoled(I)I"));
    for color in [
        "0x121212", "0x161616", "0x161823", "0x181818", "0x1e1e1e", "0x151515",
    ] {
        assert!(dynamic.contains(color), "AMOLED remap missing {color}");
    }
    assert!(amoled.contains(".method public static applyDarkMode(Landroid/content/Context;)V"));
    assert!(amoled.contains("fotok_amoled_saved_dark_mode"));
    assert!(amoled.contains("\"sp_dark_mode\""));
    assert!(amoled.contains("\"dark_mode\""));
    assert!(init_provider.contains("FoTokAmoled;->applyDarkMode(Landroid/content/Context;)V"));
}
