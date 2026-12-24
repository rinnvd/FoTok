use std::fs;
use std::path::PathBuf;

fn provider_template() -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join("android/smali/dev/fotok/bridge/startup/FoTokInitProvider.smali"))
        .expect("read init provider")
}

#[test]
fn first_run_sets_tiktok_theme_to_follow_the_device() {
    let provider = provider_template();
    let method_start = provider
        .find(".method private static initializeSystemTheme")
        .expect("system theme method");
    let method_end = provider[method_start..]
        .find(".end method")
        .map(|offset| method_start + offset)
        .expect("system theme method end");
    let theme = &provider[method_start..method_end];

    assert!(theme.contains("fotok.stock_theme.system_initialized"));
    assert!(theme.contains(r#"const-string v1, "sp_dark_mode""#));
    assert!(theme.contains(r#"const-string v1, "dark_mode""#));
    assert!(theme.contains("const/4 v2, -0x1"));
    assert!(theme.contains(
        "SharedPreferences$Editor;->putInt(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;"
    ));
    assert!(!theme.contains("SharedPreferences$Editor;->commit()Z"));

    let apply_offsets: Vec<usize> = theme
        .match_indices("SharedPreferences$Editor;->apply()V")
        .map(|(offset, _)| offset)
        .collect();
    assert_eq!(apply_offsets.len(), 2);

    let dark_mode_write = theme
        .find("SharedPreferences$Editor;->putInt")
        .expect("dark mode write");
    let sentinel_write = theme
        .find("SharedPreferences$Editor;->putBoolean")
        .expect("one-time sentinel write");
    assert!(dark_mode_write < apply_offsets[0]);
    assert!(apply_offsets[0] < sentinel_write);
    assert!(sentinel_write < apply_offsets[1]);
}

#[test]
fn native_load_failure_does_not_skip_theme_initialization() {
    let provider = provider_template();

    let load_catch = provider
        .find(".catchall {:try_load_start .. :try_load_end} :load_error")
        .expect("isolated native load catch");
    let initialize_label = provider.find(":initialize").expect("initialize label");
    let theme_initialization = provider
        .find("FoTokInitProvider;->initializeSystemTheme")
        .expect("theme initialization call");
    assert!(load_catch < initialize_label);
    assert!(initialize_label < theme_initialization);
}
