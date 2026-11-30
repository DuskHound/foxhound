# PortWatch evidence runbook — DuskHound/foxhound (RTX 4070)

This file documents how to reproduce the local evidence on this machine. It contains no game files, keys or download links. You supply your own lawful copy of the title.

## Build (verified 2026-11-30)
- Repo: `DuskHound/foxhound` @ `7281175` (GPL-3.0, fork of `readmet3xt-lab/foxhound`), Rust 1.98.1 via `rust-toolchain.toml`.
- `cargo build --release --locked` → finished in 3m 00s, exit 0; `target/release/victory.exe` 11,284,992 B.

## Run (Series S / 1080p smoke, verified)
```powershell
$env:VICTORY_GAME_DIR = '<your own copy>'
$env:VICTORY_CACHE_DIR = 'C:\Users\Aaron\AppData\Local\Temp\opencode\victory-cache-fox'
$env:VICTORY_DATA_DIR  = 'C:\Users\Aaron\AppData\Local\Temp\opencode\victory-data-fox'
$env:VICTORY_NO_WATCHDOG = '1'
& .\target\release\victory.exe run "$env:VICTORY_GAME_DIR\game_scarlett_master.exe" --console series-s --execute
```

## Measured result on this box (2026-11-30)
- Hardware: NVIDIA RTX 4070 12 GB, driver 610.88, SM 8.9, 1920x1080 window.
- 100 s stable; typical log line `30.0 fps, 33.3 ms/frame, 19 draws/frame, dropped 0 without a host pipeline`.
- All import groups bound with **0 missing**, including the dump's real `bink2scarlett.dll` and `libhttpclient.gdk.dll`.
- Captures show the visible **ACCOUNT PICKER** menu (`PLAYER Ⓐ`), i.e. PortWatch Main menu (30%), self-reported.
- Logs/captures are kept in the separate `PROJECT/evidence_portwatch/` folder, not in this fork.

## Keyboard → gamepad (from `crates/victory-hle/src/modules/gameinput.rs`)
Enter = A, Backspace = B, Tab = View, Esc = Menu, arrows = DPAD, WASD/IJKL = sticks, Q/E = shoulders, Z/C = triggers.

## DLSS run measured (30 Nov, 1080-ish internal → 1440p output)
Launcher: `-Res 1080to1440 -Dlss quality -NoPrepare` with `VICTORY_STREAMLINE_DIR=C:\dev\sdk\bin\x64`. Log: `PROJECT/evidence_portwatch/dlss_launcher.log`.
- Launcher reported: `display 2560x1440 SDR, scene 1706x960 through the title's FidelityFX path (quality)`, `DLSS on, frame generation off`, Streamline SDK 2.14.16 loaded from NVIDIA-signed DLLs (`upscaler-check` exit 0 on this RTX 4070).
- Captures: `dlss_t2.png` NAVIGATION EXPERIENCE setup, `dlss_t4.png` final legal CONFIRM gate — both fully rendered at 1440p.
- Title bar during first-run setup screens showed 14-16 fps / 63-71 ms, but the steady-state log line at 13:36:57 is `frame times: 30 frames, median 34.2 ms, p95 35.3, p99 35.5, 0 over 50 ms` — i.e. ~29 fps when the title is actually submitting. The slow screens are title-side (`the card about 0% busy`, `the rest while the title had not submitted`), not a layer bottleneck.
- DLSS upscaling count is 0 during setup because the title's FFX path is not used yet; it should engage in gameplay.

## Director's resolution choice (30 Nov)
Run **1080p internal → 2560×1440 output** on this RTX 4070 / 1440p monitor, with DLSS Quality and all layer fixes active, frame generation off. Foxhound's launcher option is `-Res 1080to1440 -Dlss quality`; internally it sets `VICTORY_RENDER_1080P=1`, `VICTORY_DLSS=1`, `VICTORY_DLSS_MODE=quality`, `VICTORY_STREAMLINE_DIR=C:\dev\sdk\bin\x64`. This renders ~44% fewer pixels than the 1440p-native Series X profile and outputs at the monitor's native resolution, so it should be the best-looking/fastest configuration on this hardware. It is **not** PortWatch Lab's standard (1440p rendered + 4K output), so it is evidence for "as good as possible on this box", not a Lab score.

## What is still needed for a PortWatch score
- Lab-compliant run: 1440p rendered + 4K output with DLSS Quality, **no frame generation**, screenshot or frame-time log.
- `victory translate --validate --pipelines` log.
- Video/stream link, fps/draws/session/crash log, named PC specs and save/checkpoint proof.
- An issue on `4lwayz/portwatch-vi` and manual review. Do not claim verified or 100% before that.
