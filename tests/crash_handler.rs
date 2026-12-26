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
fn crash_handler_posts_background_toast_to_main_looper() {
    let bridge = project_root().join("android/smali/dev/fotok/bridge/diagnostics");
    let handler = read(bridge.join("FoTokCrashHandler.smali"));
    let show = method(&handler, ".method private static showCrashUi(");
    assert!(
        show.contains("Ldev/fotok/bridge/FoTokCrashToastRunnable;->post(Landroid/content/Context;Ljava/lang/String;)V"),
        "background crash notifications must be posted through the toast runnable"
    );
    assert!(
        !show.contains("Landroid/widget/Toast;->makeText"),
        "showCrashUi must not create a toast on the crashing thread"
    );

    let toast = read(bridge.join("FoTokCrashToastRunnable.smali"));
    assert!(toast.contains(".implements Ljava/lang/Runnable;"));
    let post = method(&toast, ".method public static post(");
    assert!(post.contains("Landroid/os/Looper;->getMainLooper()Landroid/os/Looper;"));
    assert!(post.contains("Landroid/os/Handler;->post(Ljava/lang/Runnable;)Z"));
    let run = method(&toast, ".method public run()V");
    assert!(run.contains("Landroid/widget/Toast;->makeText"));
    assert!(run.contains(".catchall"));
}
