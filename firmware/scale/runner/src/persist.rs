//! Calibration persistence: one flash page, read/written directly through
//! the raw NVMC address — deliberately outside this app's own FLASH region
//! (see `memory.x`), so the linker never places code/data there and there's
//! no risk of collision with it.
//!
//! Flash survives both resets *and* power loss, unlike RAM, at the cost of
//! an erase-cycle limit (~10,000 per page — a complete non-issue at
//! "calibrate occasionally" frequency) and a brief (tens of ms) system-wide
//! stall while a page erase is in progress, since the CPU can't fetch code
//! from flash during that window. Both are fine for something that only
//! happens when a calibration is deliberately completed.

use embassy_nrf::nvmc::{Nvmc, PAGE_SIZE};
use embedded_storage::nor_flash::{NorFlash, ReadNorFlash};
use load_cell::RawCounts;

/// First byte past the end of this app's own FLASH region (`memory.x`:
/// `ORIGIN = 0x1000, LENGTH = 0xDF000` → ends at `0xE0000`), and well short
/// of the Adafruit bootloader's own reserved flash (starts at `0xF4000`).
const SETTINGS_PAGE_ADDR: u32 = 0x000E_0000;

const MAGIC: u32 = 0xCA11_B001;
const RECORD_LEN: usize = 12; // magic(4) + counts_per_gram(4) + zero_counts(4)

/// Loads a previously saved calibration, if the page holds a validly-tagged
/// record. Returns `None` on a genuine first boot (blank/erased flash reads
/// as all `0xFF`, which won't match `MAGIC`) or if the value looks corrupt.
pub fn load(nvmc: &mut Nvmc<'_>) -> Option<(f32, RawCounts)> {
    let mut buf = [0u8; RECORD_LEN];
    nvmc.read(SETTINGS_PAGE_ADDR, &mut buf).ok()?;

    let magic = u32::from_le_bytes(buf[0..4].try_into().unwrap());
    let counts_per_gram = f32::from_le_bytes(buf[4..8].try_into().unwrap());
    let zero_counts = i32::from_le_bytes(buf[8..12].try_into().unwrap());

    if magic == MAGIC && counts_per_gram.is_finite() && counts_per_gram.abs() > 1.0 {
        Some((counts_per_gram, zero_counts))
    } else {
        None
    }
}

/// Erases and rewrites the settings page with a new calibration record.
/// Blocks for the duration of the page erase (see module docs) — only call
/// this right after a calibration wizard actually completes, not on any
/// kind of hot path.
pub fn store(nvmc: &mut Nvmc<'_>, counts_per_gram: f32, zero_counts: RawCounts) {
    let mut buf = [0u8; RECORD_LEN];
    buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    buf[4..8].copy_from_slice(&counts_per_gram.to_le_bytes());
    buf[8..12].copy_from_slice(&zero_counts.to_le_bytes());

    let page_end = SETTINGS_PAGE_ADDR + PAGE_SIZE as u32;
    if nvmc.erase(SETTINGS_PAGE_ADDR, page_end).is_ok() {
        let _ = nvmc.write(SETTINGS_PAGE_ADDR, &buf);
    }
}
