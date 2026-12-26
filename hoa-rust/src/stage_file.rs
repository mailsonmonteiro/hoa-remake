//! Playing a stage file from outside the game: a .json dropped on it, or
//! `window.hoaPlayStage(text)` on its page (web/index.html). See
//! assets/stages/FORMAT.md.

use crate::stages::StageMap;
use macroquad::prelude::get_dropped_files;
use std::cell::RefCell;

/// Far more than any stage needs.
const MAX_BYTES: usize = 2_000_000;

thread_local! {
    static READY: RefCell<Option<&'static StageMap>> = const { RefCell::new(None) };
    static WHY_NOT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn read(bytes: &[u8]) -> Result<&'static StageMap, String> {
    if bytes.len() > MAX_BYTES {
        return Err("That file is too big for a stage".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "That isn't a stage file")?;
    // Kept for as long as the game runs: a run holds on to its land.
    StageMap::parse(text.trim_start_matches('\u{feff}')).map(|m| &*Box::leak(Box::new(m)))
}

/// A stage waiting to be played, or why the file dropped on the game can't be.
pub fn waiting() -> Option<Result<&'static StageMap, String>> {
    if let Some(m) = READY.with(|r| r.borrow_mut().take()) {
        return Some(Ok(m));
    }
    let f = get_dropped_files().into_iter().next()?;
    Some(read(&f.bytes?))
}

/// Called by the page with a text it put in memory from `allocate_vec_u8`.
/// Returns 0 when the stage will be played, or the length of the reason that
/// `hoa_stage_why_not` points at.
///
/// # Safety
/// `ptr` and `len` must describe such a buffer, and it can't be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hoa_play_stage(ptr: *mut u8, len: usize) -> usize {
    let bytes = unsafe { Vec::from_raw_parts(ptr, len, len) };
    match read(&bytes) {
        Ok(m) => {
            READY.with(|r| *r.borrow_mut() = Some(m));
            0
        }
        Err(e) => WHY_NOT.with(|w| {
            *w.borrow_mut() = e;
            w.borrow().len()
        }),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn hoa_stage_why_not() -> *const u8 {
    WHY_NOT.with(|w| w.borrow().as_ptr())
}
