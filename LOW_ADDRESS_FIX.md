# Low-address early reservation fix (VIctory-NVIDIA PR #88, ported 30 Nov)

## Why
Upstream foxhound issue #9/#48/#53 and multiple testers report the title's ray-tracing structure builder failing with `D3D12 XDXR Error: Failed to allocate upload buffer` or a null write right after a memory call, 35-45 s into the game. The owner states the title runs out of space **inside its own allocator** in `[4 GiB, 2^37)`; our layer refuses nothing. The same problem was fixed in VIctory-NVIDIA PR #88.

Our own runs on this RTX 4070 hit the null write after the legal CONFIRM gate (`0xc0000005` at title `+0x23cf683`), matching that family.

## What was ported (three exact changes)
1. `crates/victory-gpu/src/upload.rs` — `reserve_early()` reserves `VICTORY_LOW_EARLY_MB` of 64 MiB pieces in the low range before the title spreads its mappings; `reserve()` consumes a reserved piece first (`from_early`). Costs no memory until committed. Default 0 MB unless the switch is set.
2. `crates/victory-gpu/src/host.rs` — call `crate::upload::reserve_early()` once when the host D3D12 device is ready.
3. `crates/victory-gpu/src/memory.rs` — after a failed arena attempt, skip further attempts for the rest of the frame (the builder asks thousands of times a frame), and release a reservation whose shadow copy could not be made.

## Verification
- `cargo check --release --locked` → **exit 0**, finished in 1m 30s.
- Full `cargo build --release --locked` was blocked because `target/release/victory.exe` was in use by the translate-validation and game-run processes; rerun when they finish.

## Test plan
Run DLSS Quality, Series S or X, with `VICTORY_LOW_EARLY_MB=3200` (the PR's value when the structure builder is on) and confirm the CONFIRM-gate crash is gone. `VICTORY_BVH_BUILDER` is not required for `reserve_early` with the explicit switch. Compare against the same run without the switch.

## Attribution
Code derived from `https://github.com/trustno1-coder/VIctory-NVIDIA/pull/88` (GPL-3.0, same licence as this fork). No game files involved.
