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
