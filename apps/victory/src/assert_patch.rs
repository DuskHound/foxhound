//! Optional patch for the title's deliberate "GPU Loc Sig" assert.
//!
//! During the intro's Prestream stage the title calls a string/hash check
//! ("GPU Loc Sig") and, when it fails, executes a hard-coded null write at
//! RVA `0x23cf683` (`mov dword ptr [0], 0x4d8bd421`). That is an intentional
//! abort, not an accidental dereference. On this RTX 4070 the check fails
//! with and without DLSS and with the PR #88 low-address reservation, so the
//! only way past it is to skip the abort itself.
//!
//! `VICTORY_SKIP_GPU_LOC_ASSERT=1` replaces the 11-byte trap with NOPs. The
//! bytes and the build hash are both verified first: on any other build the
//! patch is refused. No game file is modified on disk; this changes only the
//! prepared image the loader maps, as the existing display patches already do.

use anyhow::{Context, Result};
use victory_loader::PreparedImage;

/// Build whose image was disassembled (blake3 prefix as printed at run start).
const BUILD_PREFIX: &str = "b99f876b";
/// RVA of the deliberate null write.
const ASSERT_RVA: u32 = 0x23cf683;
/// `mov dword ptr [0], 0x4d8bd421` (11 bytes).
const TRAP: [u8; 11] = [0xc7, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0x21, 0xd4, 0x8b, 0x4d];
/// Second abort reached after the first is skipped: `mov dword ptr [0], 0`.
const TRAP2_RVA: u32 = 0x2215c35;
const TRAP2: [u8; 11] = [0xc7, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
/// `jmp +10` from the first byte: the 2-byte jump ends at `+0x2215c37`,
/// so +10 lands at `+0x2215c41`, past the `int3` at `+0x2215c40`.
const JMP_OVER_INT3: [u8; 11] = [0xeb, 0x0a, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90];

pub(super) fn prepare(image: &mut PreparedImage) -> Result<bool> {
    if std::env::var("VICTORY_SKIP_GPU_LOC_ASSERT").as_deref() != Ok("1") {
        return Ok(false);
    }
    let hash = image.original_hash.to_hex();
    anyhow::ensure!(hash.starts_with(BUILD_PREFIX), "GPU Loc Sig patch refused: build {hash} is not {BUILD_PREFIX}");
    let offset = image
        .info
        .rva_to_file_offset(ASSERT_RVA)
        .context("GPU Loc Sig patch: assert RVA missing")? as usize;
    let bytes = image
        .bytes
        .get_mut(offset..offset + TRAP.len())
        .context("GPU Loc Sig patch: assert bytes truncated")?;
    anyhow::ensure!(bytes == TRAP, "GPU Loc Sig patch: unexpected bytes at {ASSERT_RVA:#x}");
    bytes.fill(0x90);
    println!("patch       skipped GPU Loc Sig assert at {ASSERT_RVA:#x} (VICTORY_SKIP_GPU_LOC_ASSERT=1)");

    let offset2 = image
        .info
        .rva_to_file_offset(TRAP2_RVA)
        .context("GPU Loc Sig patch: second assert RVA missing")? as usize;
    let bytes2 = image
        .bytes
        .get_mut(offset2..offset2 + TRAP2.len())
        .context("GPU Loc Sig patch: second assert bytes truncated")?;
    anyhow::ensure!(bytes2 == TRAP2, "GPU Loc Sig patch: unexpected bytes at {TRAP2_RVA:#x}");
    bytes2.copy_from_slice(&JMP_OVER_INT3);
    println!("patch       skipped second GPU Loc Sig abort at {TRAP2_RVA:#x}");
    Ok(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn trap_is_eleven_bytes_and_nops_fit() {
        assert_eq!(super::TRAP.len(), 11);
        assert_eq!([0x90u8; 11].len(), super::TRAP.len());
    }
}
