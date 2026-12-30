# Changelog

All agent changes, newest first. Format: date, change, files, evidence, status.

## 2026-12-30 04:27 UTC — Export fixed APK to shared Downloads
- **Changed:** Copied the re-signed fixed APK to `/storage/emulated/0/Download/OpenCode/FoTok-48.0.4-arm64-ec45ab1.apk` per user request. Installed FoTok was not modified or uninstalled.
- **Files:** `/storage/emulated/0/Download/OpenCode/FoTok-48.0.4-arm64-ec45ab1.apk` (from `dist/FoTok-48.0.4-arm64-ec45ab1-local.apk`), `handoff.md`, `changelog.md`.
- **Why:** User asked to move the fixed APK to the shared OpenCode download folder.
- **Verified:** SHA-256 of exported file `42faf79b02184fe0c6d9796989b698783bbbd65f78d68478f7eba96f308f23f2`, size 588M on shared storage; same hash as local signed artifact. Shared-storage ownership matches folder (`10221:1023`).
- **Status:** verified (export only; not installed).

## 2026-12-30 04:24 UTC — Verify CI DEX and diagnose update signing
- **Changed:** Verified the real `classes60.dex` from CI artifact `18210200509` in the isolated Android harness. Re-signed the CI artifact with the local debug key because the CI key was random. Documented that the re-signed APK cannot update the installed FoTok in place. No app data or installed FoTok changed; test package `dev.fotok.mediatest` removed.
- **Files:** `target/classes60-ci.dex` (extracted from CI artifact), `dist/FoTok-48.0.4-arm64-ec45ab1.apk`, `dist/FoTok-48.0.4-arm64-ec45ab1-local.apk`, `handoff.md`, `changelog.md`.
- **Why:** Confirm the shipped DEX contains the fix and determine whether an in-place update is possible without data loss.
- **Verified:** `bash /tmp/opencode/ft-media-test/apk.sh new` with the CI `classes60.dex` → `PASS 4` (ByteVC2→HEVC, HEVC direct, ByteVC2 only fails cleanly, two ByteVC2→HEVC), no test rows left. Re-signed APK verifies v2/v3 with debug cert `a881276a...` and all 26,569 non-`META-INF` entries are byte-identical to the CI artifact (size 616,315,544 B, SHA-256 `42faf79b02184fe0c6d9796989b698783bbbd65f78d68478f7eba96f308f23f2`). Installed APK cert is `6c5542de...`; no matching keystore exists in searched local/sdcard/host locations. `pm uninstall dev.fotok.mediatest` → Success. `shared_prefs/fotok.xml` hash remains `fb0ba715f641f955481652fdd6879caadde96ed10c427f92f058bb0355a2e439`.
- **Status:** verified (tests and signature mismatch); in-place install blocked pending user decision.

## 2026-12-30 04:16 UTC — Build and sign the corrected downloader
- **Changed:** Added a second consecutive unsupported variant to the local Android test. Prepared `/tmp/opencode/ft-media-test/install-build.sh` to check installed APK and preference hashes. Built APK artifact `18210200509` from `ec45ab1`.
- **Files:** `/tmp/opencode/ft-media-test/{Probe.java,apk.sh,verify-build.sh,install-build.sh}`, `target/probe-new.dex`, `handoff.md`, `changelog.md`.
- **Why:** Verify the retry chain and CI packaging before installing.
- **Verified:** `bash /tmp/opencode/ft-media-test/apk.sh new` → PASS 4, zero leftover MediaStore test rows. `gh run watch 52674013248 --repo rinnvd/FoTok --interval 30 --exit-status` → 0, build/sign/verify/upload succeeded in 15m58s.
- **Status:** verified (source fixtures and CI).

## 2026-12-30 04:02 UTC — Publish the download fix to the build branch
- **Changed:** Pushed `ec45ab1` to `fork/main` and dispatched build `52674013248`. Tested the actual previous `classes60.dex` as a control. Prepared `/tmp/opencode/ft-media-test/verify-build.sh` for the signed artifact.
- **Files:** `handoff.md`, `changelog.md`, temporary `target/previous-gallery-check.apk`, `target/probe-old.dex`, `target/ft-probe.zip`, `/tmp/opencode/ft-media-test/`.
- **Why:** Compare the release DEX against the same Android fixtures and require a matching signer before updating.
- **Verified:** `cargo test --quiet --locked --bin fotok -j 2 -- media_and_feed infrastructure::write_bridge_smali` → 34 passed, 0 failed; `git push fork HEAD:main` → 0. The old release reproduced false success and its test record was deleted. `apksigner verify` for the declared minimum failed (missing JAR signature); SDK 37 `apksigner verify --min-sdk-version 36 --print-certs` verified v3 on the phone's API level. `unzip -lv` showed 61 stored DEX files, 297 compressed libraries, one stored library.
- **Status:** verified (project tests and prior release control); signed artifact pending.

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
