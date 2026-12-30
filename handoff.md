# FoTok handoff

Updated: 2026-12-30 04:24 UTC. Working directory: `/root/projects/FoTok`.
Every claim was true when written; re-check branches, CI runs, files, and processes before acting.

## Goal

Fix downloads that report success but appear only in MediaStore Audio. Preserve APK compression, preferences and unrelated features.

## State of play

- Android 16 reclassified a ByteVC2 MP4 as audio on publication. The HEVC control stayed in Video. Both were inserted as video/mp4 and both had audio first. The previous downloader reproduced the false success in a separate instrumentation APK. Four local cases passed, including two consecutive unsupported variants. CI `52674013248` succeeded in 15m58s for `ec45ab1`, and its actual `classes60.dex` also passed `PASS 4` on the phone. The artifact cannot update the installed FoTok in place: CI signed with a random debug key (`32ceef67...`), the installed APK uses a different certificate (`6c5542de...`), and no matching keystore was found. Re-signed artifact `dist/FoTok-48.0.4-arm64-ec45ab1-local.apk` has identical contents but debug cert `a881276a...`, so installing it over the current FoTok would require uninstall/reinstall (data reset or backup/restore). User confirmation is required before uninstalling. Live network verification is still pending.
- Done and verified: release profiling (`opt-level="z"`, fat LTO), crash toast main-looper fix, AMOLED theme (with fixed condition inversion), hide feed UI overlay, Rust GIF encoder (`FoTokGifEncoder`), off-state hook overhead reduction (overlay listener gated by active setting; cached context/prefs in `FoTokFeedFilter`, `FoTokAbOverrides`, `FoTokRegion`).
- Verification for `7b5a427` complete: CI `52278546933` success, APK installed (`lastUpdateTime=2026-12-28 19:07:19`), JNI GIF symbol present, hide UI ON hides caption/music/buttons as before, hide UI OFF restores full overlay, no fatal crash; canonical prefs and `sp_dark_mode=-1` restored.
- Abandoned/failed attempts (why): AMOLED first build forced all colors black because smali `if-ne`/`if-eqz` checks were inverted; fixed in `e2c0020`. Feed overlay first hook failed APK assembly because `p1` exceeded the 4-bit `invoke-static` register range; fixed with `move-object/from16` in `f60c25a`. GIF test failed CI clippy `manual_is_multiple_of`; fixed with `.is_multiple_of()` in `835aeb3`.
- Device CPU comparison vs TikTok ori is noisy (feed/video/JIT variance). Post-install probe for `7b5a427` (2 alternating runs each): FoTok idle 40.36%/29.48% (median 34.9%), TikTok 28.43%/77.14% (median 52.8%); FoTok scroll 145.09%/131.01% (median 138.1%), TikTok 147.60%/164.96% (median 156.3%). FoTok was lower in median on this probe, but the spread is large; treat the off-state cut as structural (zero pre-draw listeners when hide UI is off, cached context/prefs) rather than a proven CPU win.

## Changes made

| Change | Files | Why | Status |
|---|---|---|---|
| 2026-12-30 03:46 UTC: validate pending video tracks, retry the next sorted variant, check publication | `android/smali/dev/fotok/bridge/downloads/FoTokMedia{DownloadTask,Downloader,Variant}.smali`, `src/bin/fotok/smali_patcher/tests/media_and_feed.rs`, `handoff.md`, `changelog.md` | ByteVC2 was indexed as audio | verified (isolated Android test) |
| AMOLED theme + hide feed elements + fixes | `android/smali/dev/fotok/bridge/appearance/colors/FoTokAmoled.smali`, `FoTokDynamicColors.smali`, `settings/FoTokSectionUi.smali`, `settings/FoTokUi.smali`, `startup/FoTokInitProvider.smali`, `FoTokFeedOverlay.java/.smali`, `transforms/feed_ui.rs`, locales, `catalog.rs` | Feature request #4 from TikTokPatchXposed comparison | verified (CI `52153201221`, device test) |
| Rust GIF encoder via JNI | `src/bridge/gif.rs`, `src/android_exports.rs`, `android/java/.../FoTokGifEncoder.java`, regenerated smali, removed nested encoder smali, catalog/verifier/tests/fixture | Fast Anything showed Java GIF encoding 512×512×30 = 2.16 s elapsed / 2.39 s CPU / 151 MB RSS | verified (CI `52261712717`, host JNI `match=true`) |
| Release size profile | `Cargo.toml` | User asked shrink with opt-level z/s, LTO, codegen-units=1 | verified (CI `52120722547`; `libfotok.so` 831,320→753,088 B arm64) |
| Crash toast on main looper | `FoTokCrashHandler.smali`, `FoTokCrashToastRunnable.smali`, `catalog.rs`, `tests/crash_handler.rs` | Fix background `Toast.makeText` crash | verified (CI `51927765718`, device) |
| Off-state CPU/battery overhead cut | `FoTokFeedOverlay.java/.smali` (`$PreDraw`), `FoTokFeedFilter.smali`, `FoTokAbOverrides.smali`, `FoTokRegion.smali`, `tests/amoled_overlay.rs`, `handoff.md`, `changelog.md` | Default-off overlay was adding pre-draw callbacks every frame; feed/AB/region hooks did `ActivityThread` reflection per call | verified (CI `52278546933`, device smoke/hide UI, CPU probe) |

## Results and evidence

- 2026-12-30 04:24 UTC: CI artifact DEX test with the actual CI `classes60.dex` → `PASS 4` (ByteVC2→HEVC, direct HEVC, unsupported-only fails with no row, two unsupported then compatible succeeds); test package uninstalled and no test rows remain. CI artifact SHA-256 `94741215468afcfac2949a89e09801ef555d3f376011eb90a90bc59dc1a47ae1`; re-signed local artifact SHA-256 `42faf79b02184fe0c6d9796989b698783bbbd65f78d68478f7eba96f308f23f2`, 616,315,544 B, v2/v3 verified with cert SHA-256 `a881276ad193b1cae3f23554ec972e341d277d890fc10188b2726b5434e1d07d`; 26,569 non-`META-INF` entries byte-identical to CI artifact. Installed APK cert is `6c5542de6894756b239796d09d9c068c3070ebde04877b860a707534bb15a664`; no keystore in `/root`, `/root/projects/FoTok`, `/tmp/opencode`, `/storage/emulated/0/Download`, `/data/local/tmp`, or `/data/misc` matched it. Current `shared_prefs/fotok.xml` hash is `fb0ba715f641f955481652fdd6879caadde96ed10c427f92f058bb0355a2e439`; FoTok was force-stopped for a pre-install snapshot, not uninstalled.
- 2026-12-30 04:02 UTC: `cargo test --quiet --locked --bin fotok -j 2 -- media_and_feed infrastructure::write_bridge_smali` → 34 passed, 0 failed. `git push fork HEAD:main` → `ec45ab1`. CI `52674013248` dispatched. Repeated the negative control with the previous APK's `classes60.dex`: one audio row and a success toast. APK checks target API 36, the phone's SDK.
- `bash /tmp/opencode/ft-media-test/apk.sh old` reproduced an audio row and a video success toast. `apk.sh new` → `PASS 3`: ByteVC2 → HEVC and direct HEVC each left one 720×1280 video/mp4, pending=0; ByteVC2 alone reported failure with no row. The test supplied local MP4s instead of network responses and intercepted toasts. `pm uninstall dev.fotok.mediatest` → Success. No test rows remain. `cargo check --locked --bin fotok --tests -j 2`, `cargo fmt --all -- --check`, `git diff --check` → 0. No preference A/B tests or writes; current preferences differ from the historical backup, which was unavailable.
- GIF benchmark (host JVM Java old vs Rust native, 512×512×30):
  - Java: Fast Anything `resources` median elapsed 2.160 s, CPU 2.39 s, peak RSS 151.2 MB.
  - Rust: Fast Anything `resources` median elapsed 0.746 s, CPU 0.614 s, peak RSS 12.9 MB.
  - Output byte-identical: `bytes=8950203 sum=1012680515`; 3 fixtures matched via Java wrapper + real JNI library (`match=true`).
  - Tests: `cargo test --lib bridge::gif` (2 passed), `cargo test --bin fotok infrastructure` (8 passed), `cargo test --test sticker_download` (6 passed), `cargo test --test amoled_overlay` (3 passed), `cargo test --lib` (41 passed), `session_export`/`compat48_runtime` passed.
- AMOLED/hide UI device checks: AMOLED ON sets `sp_dark_mode=2` and restores `-1` on OFF; settings page opens; hide UI removed side buttons/music disc/author+caption without crash.
- `7b5a427` verification: CI `52278546933` success; artifact `FoTok.apk` 616,315,544 B installed; `lib/arm64-v8a/libfotok.so` 761,816 B contains `Java_dev_fotok_bridge_FoTokGifEncoder_encodeFrame`; hide UI ON screenshot shows caption and music disc hidden, OFF screenshot restores full overlay; no fatal exception in logcat; launch `TotalTime` 1,436/1,464 ms, PSS 806,436/878,800 KB (vs TikTok 1,071,304/1,021,682 KB on the same probe); prefs hash `8ca88243...` and `sp_dark_mode=-1` restored.
- Comparison vs TikTok ori latest (3 alternating cold starts each, 12 s settle):
  - Startup `TotalTime` median FoTok 1,131 ms vs TikTok 1,525 ms.
  - Memory median: TOTAL PSS 852,753 vs 990,299 KB; VmSwap 99,676 vs 152,940 KB; Java Heap 91,980 vs 150,472 KB; Native Heap 148,428 vs 142,376 KB; Graphics 45,529 vs 44,823 KB.
  - Storage: FoTok single arm64 APK 616,315,544 B (only `lib/arm64-v8a`, 298 libs) vs TikTok 74 split APKs totaling 544,233,315 B; data dir FoTok 3,422,585 KB vs TikTok 4,034,171 KB (depends on usage/media).
  - CPU: post-`7b5a427` probe: FoTok idle median 34.9% (40.36/29.48) vs TikTok 52.8% (28.43/77.14); scroll FoTok median 138.1% (145.09/131.01) vs TikTok 156.3% (147.60/164.96). High variance; structural off-state cut is the reliable result.
- Current device prefs: `shared_prefs/fotok.xml` hash `fb0ba715f641f955481652fdd6879caadde96ed10c427f92f058bb0355a2e439` (historical backup `/tmp/opencode/fotok-prefs-user-current.xml` is no longer present).

## Open decisions

- Update path for the fixed APK: installed FoTok cert `6c5542de...` has no known private key. Options: user confirms backup + uninstall + install fixed APK + restore `/data/user/0`/`user_de` app data, or user supplies the original keystore. Do not uninstall without explicit confirmation.
- Whether to re-enable user's AMOLED pref after tests (canonical prefs were restored per requirement).
- Whether to optimize `FoTokCommentFilter` next (cache parsed rules / optional batch Rust).
- Whether to investigate the noisy FoTok feed CPU difference with a longer `simpleperf` capture on identical content.

## Next steps

1. User asked only to export the fixed APK to `/storage/emulated/0/Download/OpenCode/FoTok-48.0.4-arm64-ec45ab1.apk`; done and verified. Installed FoTok is unchanged; user has not approved uninstall/reinstall or provided the old keystore.
2. If the user later wants it installed over current FoTok without uninstall, obtain the original keystore. Otherwise agree on backup/uninstall/reinstall and then verify prefs hash and run a live network download check.

## Pointers

- Repo root: `/root/projects/FoTok`; branch `ci/fork-debug-build`, remote `fork` = `rinnvd/FoTok`; latest commits `b937c4e` (docs), `7b5a427` (code), `835aeb3`.
- Exported artifacts: `/storage/emulated/0/Download/OpenCode/FoTok-48.0.4-arm64-ec45ab1.apk` (fixed APK, SHA-256 `42faf79b02184fe0c6d9796989b698783bbbd65f78d68478f7eba96f308f23f2`), `/storage/emulated/0/Download/OpenCode/FoTok-48.0.4-arm64-7b5a427.apk`, `FoTok-hasil-cek-dan-perbandingan-7b5a427.md`, `handoff.md`, `changelog.md`.
- CI/artifact scripts: `/tmp/opencode/dl_artifact_parallel.sh`; gh binary `/tmp/opencode/ghbin/gh_2.108.0_linux_arm64/bin/gh`.
- Device measurement scripts: `/tmp/opencode/compare_latest.sh`, `/tmp/opencode/compare_settings.sh`, `/tmp/opencode/cpu_probe.sh`; outputs `/tmp/opencode/compare-latest.txt`, `compare-settings.txt`, `cpu-probe.txt`.
- GIF fixtures/test: `tests/fixtures/gif/reference.bin`, `/tmp/opencode/gifbench-rs` (disposable Rust benchmark), `/tmp/opencode/javabench` (disposable Java benchmark).
- TikTok ori package: `com.ss.android.ugc.trill`; FoTok: `com.zhiliaoapp.musically`; settings activities use `com.ss.android.ugc.aweme.setting.ui.SettingContainerActivity`.

## Suggested skills

`fast-anything`, `fast-optimize`, `fast-resources`, `rust-router`, `rust-performance`, `handoff`.
