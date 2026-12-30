# Changelog

All agent changes, newest first. Format: date, change, files, evidence, status.

## 2026-12-30 03:46 UTC — Prevent false video download success for unsupported tracks
- **Changed:** Inspect the pending video with MediaMetadataRetriever, discard unreadable attempts and try the next sorted variant. Check the publication update count before indicating success. Added regression checks. No APK packaging changes.
- **Files:** `android/smali/dev/fotok/bridge/downloads/FoTokMediaDownloadTask.smali`, `FoTokMediaDownloader.smali`, `FoTokMediaVariant.smali`, `src/bin/fotok/smali_patcher/tests/media_and_feed.rs`, `handoff.md`, `changelog.md`. Temporary test harness: `/tmp/opencode/ft-media-test/`, ignored `target/probe*`, `target/ft-probe.zip`.
- **Why:** Publishing identical video/mp4 metadata produced audio/mp4 for ByteVC2 and video/mp4 for HEVC on Android 16. The original downloader reported both as successful video downloads.
- **Verified:** `smali assemble -j 2 -a 28` → 0. `bash /tmp/opencode/ft-media-test/apk.sh old` → assertion failed as expected; `apk.sh new` → 3/3 passed with real MediaStore and fixture streams. `cargo check --locked --bin fotok --tests -j 2`, `cargo fmt --all -- --check`, `git diff --check` → 0. `pm uninstall dev.fotok.mediatest` → Success. Removed test rows; original files and prefs preserved.
- **Status:** verified (isolated Android test); full build pending.
- **Notes:** Direct MIME update was rejected. Shell insert returned no URI; pending rows were located by name. Root deletion lacked package attribution; shell UID cleaned up the two test records. A standalone app_process probe failed due to a missing stub and provider identity; an isolated instrumentation package fixed attribution. SDK aapt2 required QEMU because the native distro aapt2 could not load SDK 36 resources.

## 2026-12-28 11:30 UTC — Export latest build result table and artifacts
- **Changed:** Added a check/comparison table document and copied latest APK, `handoff.md`, and `changelog.md` to `/storage/emulated/0/Download/OpenCode/`.
- **Files:** `/storage/emulated/0/Download/OpenCode/FoTok-hasil-cek-dan-perbandingan-7b5a427.md`, `FoTok-48.0.4-arm64-7b5a427.apk`, `handoff.md`, `changelog.md`.
- **Why:** User asked to create result/comparison tables and move Changelog, handoff, and APK to the Download/OpenCode directory.
- **Verified:** Copies and SHA-256 checked after transfer (see target directory).
- **Status:** verified

## 2026-12-28 11:00 UTC — Cut off-state CPU/battery hook overhead (verified 11:16 UTC)
- **Changed:** `FoTokFeedOverlay` only attaches `OnPreDrawListener` while `fotok.feed.hide_buttons` / `hide_music` / `hide_caption` is active; listener removed when disabled, and `FoTokFeedFilter`, `FoTokAbOverrides`, `FoTokRegion` cache `Context`/`SharedPreferences` instead of calling `ActivityThread` reflection per call.
- **Files:** `android/java/dev/fotok/bridge/FoTokFeedOverlay.java`, `android/smali/dev/fotok/bridge/feed/FoTokFeedOverlay.smali`, `android/smali/dev/fotok/bridge/feed/FoTokFeedOverlay$PreDraw.smali`, `android/smali/dev/fotok/bridge/feed/FoTokFeedFilter.smali`, `android/smali/dev/fotok/bridge/experiments/FoTokAbOverrides.smali`, `android/smali/dev/fotok/bridge/region/FoTokRegion.smali`, `tests/amoled_overlay.rs`, `handoff.md`, `changelog.md`.
- **Why:** Follow-up to FoTok vs TikTok ori comparison; reduce CPU/battery work of FoTok hooks when features are off or used per feed item.
- **Verified (11:16 UTC):** local tests as above (`amoled_overlay` 3, `media_and_feed` 33, `bridge_ui` 12, `region` 2; DEX 1,051,280 B); CI `52278546933` success; APK installed and launched; JNI GIF symbol present in `libfotok.so`; hide UI ON screenshot hides caption/music/buttons, OFF restores overlay, no fatal crash; CPU probe (2 runs each) FoTok idle median 34.9% vs TikTok 52.8%, scroll FoTok 138.1% vs TikTok 156.3%, PSS FoTok 806/879 MB vs TikTok 1,071/1,022 MB; prefs canonical hash `8ca88243...` and `sp_dark_mode=-1` restored.
- **Status:** verified
- **Notes:** CPU probe is noisy; the reliable improvement is structural (zero pre-draw callbacks/listeners when hide UI off, cached context/prefs). Post-`7b5a427` CPU numbers are better than the earlier noisy probe but should not be read as a guaranteed win.

## 2026-12-28 09:10 UTC — Move GIF frame encoding to Rust
- **Changed:** Added pure Rust adaptive-palette GIF frame encoder (`src/bridge/gif.rs`) and JNI export `Java_dev_fotok_bridge_FoTokGifEncoder_encodeFrame`; `FoTokGifEncoder.java` is now a thin header/writer wrapper; removed nested `BitWriter`, `ColorBox`, `ColorPoint`, `Palette` classes/smali; updated catalog, verifier, tests, and byte-exact fixture.
- **Files:** `src/bridge/gif.rs`, `src/bridge/mod.rs`, `src/android_exports.rs`, `android/java/dev/fotok/bridge/FoTokGifEncoder.java`, `android/smali/dev/fotok/bridge/stickers/FoTokGifEncoder.smali` (plus 4 deleted nested smali files), `src/bin/fotok/smali_patcher/bridge/catalog.rs`, `src/bin/fotok/packages/build_verifier.rs`, `src/bin/fotok/smali_patcher/tests/infrastructure.rs`, `tests/sticker_download.rs`, `tests/fixtures/gif/reference.bin`, `tests/amoled_overlay.rs` (prior entries unaffected).
- **Why:** Fast Anything diagnosis ranked `FoTokGifEncoder` as #1 CPU hotspot: Java 512×512×30 median elapsed 2.160 s, CPU 2.39 s, peak RSS 151.2 MB.
- **Verified:** `cargo test --lib bridge::gif` → 2 passed; `cargo test --lib` → 41 passed; `cargo test --test sticker_download` → 6 passed; `cargo test --test session_export` / `compat48_runtime` passed; host Java+JNI fixture `match=true`; Rust output `bytes=8950203 sum=1012680515` identical to Java; Fast Anything resources median elapsed 0.746 s, CPU 0.614 s, peak RSS 12.9 MB; CI `52261712717` success; APK symbol present.
- **Status:** verified
- **Notes:** Commit `9d3b309` failed CI clippy (`manual_is_multiple_of`); fixed in `835aeb3`.

## 2026-12-28 08:00 UTC — AMOLED theme and hide feed elements
- **Changed:** Added AMOLED appearance toggle and pure-black color remap / dark-mode persistence; added three feed hide toggles (side buttons, music disc, author+caption) backed by `FoTokFeedOverlay` injected into feed component `onViewCreated`; added localized strings and tests.
- **Files:** `android/smali/dev/fotok/bridge/appearance/colors/FoTokAmoled.smali`, `FoTokDynamicColors.smali`, `settings/FoTokSectionUi.smali`, `settings/FoTokUi.smali`, `startup/FoTokInitProvider.smali`, `android/java/dev/fotok/bridge/FoTokFeedOverlay.java`, `android/smali/dev/fotok/bridge/feed/FoTokFeedOverlay.smali`, `FoTokFeedOverlay$PreDraw.smali`, `src/bin/fotok/smali_patcher/transforms/feed_ui.rs`, `transforms/mod.rs`, `transforms/tests.rs`, `bridge/catalog.rs`, `bridge/obfuscation.rs`, `bridge/localization.rs`, locales, `tests/amoled_overlay.rs`.
- **Why:** User selected features #4 from TikTokPatchXposed comparison.
- **Verified:** CI `52153201221` success; device: AMOLED ON sets dark_mode 2/saves -1, settings opens; OFF restores -1; hide UI verified visually; prefs canonical restored.
- **Status:** verified
- **Notes:** Failed attempts: feed overlay `invoke-static {p1, v0}` invalid 5-word list (fixed with `move-object/from16`, `f60c25a`); AMOLED inverted `if-ne`/`if-eqz` made all colors black (fixed `e2c0020`).

## 2026-12-27 14:00 UTC — Shrink release binaries
- **Changed:** `[profile.release]`: `opt-level="z"`, `lto="fat"`, kept `codegen-units=1`, `panic="abort"`, `strip="symbols"`.
- **Files:** `Cargo.toml`.
- **Why:** User asked whether `opt-level=z/s`, LTO, cgu=1 shrink binary.
- **Verified:** CI `52120722547` success; host `libfotok.so` 922,240→791,168 B (−14.2%); CLI 9,384,592→8,270,392 B; Android arm64 `libfotok.so` 831,320→753,088 B; APK 616,385,176→616,307,352 B.
- **Status:** verified

## 2026-12-27 08:30 UTC — Post crash toast on main looper
- **Changed:** `FoTokCrashHandler.showCrashUi()` delegates toast to new `FoTokCrashToastRunnable.post()` using main-looper `Handler` with try/catch; smoke-tested on device.
- **Files:** `android/smali/dev/fotok/bridge/diagnostics/FoTokCrashHandler.smali`, `FoTokCrashToastRunnable.smali`, `src/bin/fotok/smali_patcher/bridge/catalog.rs`, `tests/crash_handler.rs`.
- **Why:** Fix `Can't toast on a thread that has not called Looper.prepare()` crash on background failure.
- **Verified:** `cargo test --test crash_handler` passed; CI `51927765718` success; device PID alive, no crash; prefs canonical hash `8ca88243…`.
- **Status:** verified
