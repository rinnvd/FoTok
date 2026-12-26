use std::fs;
use std::path::{Path, PathBuf};

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).expect("read project file")
}

fn method<'a>(source: &'a str, signature: &str) -> &'a str {
    source
        .split(signature)
        .nth(1)
        .and_then(|tail| tail.split(".end method").next())
        .expect("read smali method")
}

#[test]
fn deleted_message_startup_does_not_open_archive_database() {
    let deleted = read(
        project_root().join("android/smali/dev/fotok/bridge/messages/FoTokDeletedMessages.smali"),
    );
    let init = method(
        &deleted,
        ".method public static init(Landroid/content/Context;)V",
    );
    assert!(init.contains("isMainProcess(Landroid/content/Context;)Z"));
    assert!(!init.contains("DATABASE_EXECUTOR"));
    assert!(!init.contains("WorkerTask"));
    assert!(!init.contains("isEnabled(Landroid/content/Context;)Z"));
}

#[test]
fn update_scheduler_is_skipped_when_ota_is_not_configured() {
    let updates = read(project_root().join("android/java/dev/fotok/bridge/FoTokUpdates.java"));
    let start = updates
        .split_once("public static void start(Context context) {")
        .and_then(|(_, tail)| tail.split_once("  public static void show("))
        .map(|(body, _)| body)
        .expect("read update scheduler start");
    let guard = start
        .find("if (!FoTokOtaClient.isConfigured())")
        .expect("configured guard");
    let worker = start
        .find("WORK.execute")
        .expect("background scheduler work");
    assert!(guard < worker);
    assert!(start[guard..worker].contains("return;"));
}

#[test]
fn tiktok_you_filter_compiles_pattern_lazily() {
    let filter =
        read(project_root().join("android/smali/dev/fotok/bridge/feed/FoTokTikTokYouFilter.smali"));
    assert!(!filter.contains(".method static constructor <clinit>()V"));
    let matches = method(
        &filter,
        ".method public static matchesBlockedText(Ljava/lang/String;)Z",
    );
    let compile = matches
        .find("Ljava/util/regex/Pattern;->compile(Ljava/lang/String;)Ljava/util/regex/Pattern;")
        .expect("lazy pattern compile");
    let matcher = matches
        .find(
            "Ljava/util/regex/Pattern;->matcher(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;",
        )
        .expect("pattern use");
    assert!(compile < matcher);
    let init = method(
        &filter,
        ".method public static init(Landroid/content/Context;)V",
    );
    assert!(!init.contains("Pattern;->compile"));
}

#[test]
fn default_icon_pack_skips_tree_walk() {
    let asset = read(
        project_root()
            .join("android/smali/dev/fotok/bridge/appearance/icons/FoTokIconPackAsset.smali"),
    );
    let apply = asset
        .split(".method static applyToTree(")
        .nth(1)
        .and_then(|tail| tail.split(".end method").next())
        .expect("applyToTree method");
    assert_eq!(
        apply.matches("FoTokIconPackAsset;->selectedPack").count(),
        1
    );
    let default_guard = apply
        .find("const-string v1, \"default\"")
        .expect("default icon pack guard");
    let empty_guard = apply
        .find("Ljava/util/WeakHashMap;->isEmpty()Z")
        .expect("skip empty icon restoration guard");
    let walk = apply
        .find("FoTokIconPackAsset;->applyToTreeWithPack")
        .expect("icon tree walk");
    assert!(default_guard < empty_guard);
    assert!(empty_guard < walk);

    let registers = apply
        .lines()
        .find_map(|line| line.trim().strip_prefix(".registers "))
        .and_then(|count| count.parse::<u32>().ok())
        .expect("applyToTree register count");
    assert_eq!(registers, 4);
    for local in ["v2", "v3", "v4"] {
        assert!(
            !apply.contains(&format!(" {local},")) && !apply.contains(&format!(" {local}\n")),
            "applyToTree must not overwrite parameter registers with {local}"
        );
    }
}

#[test]
fn streak_scheduler_skips_work_when_disabled_and_starts_on_enable() {
    let scheduler = read(
        project_root().join("android/smali/dev/fotok/bridge/streaks/FoTokStreakScheduler.smali"),
    );
    let start = method(
        &scheduler,
        ".method public static start(Landroid/content/Context;)V",
    );
    let enabled = start
        .find("FoTokStreakScheduler;->isEnabled(Landroid/content/Context;)Z")
        .expect("autostreak enabled check");
    let started_guard = start
        .find("sget-boolean v0, Ldev/fotok/bridge/FoTokStreakScheduler;->started:Z")
        .expect("streak started guard");
    assert!(enabled < started_guard);

    let toggle =
        read(project_root().join("android/smali/dev/fotok/bridge/settings/FoTokToggleClick.smali"));
    let click = method(&toggle, ".method public onClick(Landroid/view/View;)V");
    let key = click
        .find("const-string v3, \"fotok.autostreak\"")
        .expect("autostreak toggle key");
    let start_call = click
        .find("FoTokStreakScheduler;->start(Landroid/content/Context;)V")
        .expect("autostreak scheduler start on enable");
    assert!(key < start_call);
}

#[test]
fn wallpaper_theme_registers_only_when_requested() {
    let theme = read(
        project_root()
            .join("android/smali/dev/fotok/bridge/appearance/colors/FoTokWallpaperTheme.smali"),
    );
    let register = method(
        &theme,
        ".method public static register(Landroid/content/Context;)V",
    );
    let requested = register
        .find("fotok.appearance.wallpaper_colors")
        .expect("wallpaper preference check");
    let construction = register
        .find("new-instance v0, Ldev/fotok/bridge/FoTokWallpaperTheme;")
        .expect("wallpaper theme construction");
    assert!(requested < construction);

    let toggle =
        read(project_root().join("android/smali/dev/fotok/bridge/settings/FoTokToggleClick.smali"));
    let click = method(&toggle, ".method public onClick(Landroid/view/View;)V");
    let key = click
        .find("const-string v3, \"fotok.appearance.wallpaper_colors\"")
        .expect("wallpaper toggle key");
    let register_call = click
        .find("FoTokWallpaperTheme;->register(Landroid/content/Context;)V")
        .expect("wallpaper registration on enable");
    assert!(key < register_call);

    let java = read(project_root().join("android/java/dev/fotok/bridge/FoTokWallpaperTheme.java"));
    assert!(java.contains("prefs.getBoolean(WALLPAPER, false)"));
}
