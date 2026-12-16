//! Bundled font registration for the GTK frontend.
//!
//! The OFL TTFs shipped in `resources/fonts` are registered with the
//! process fontconfig at startup, so Pango text (Fluent labels, HUD,
//! overlays) resolves the bundled families (Patrick Hand, Comic Neue,
//! Cormorant Garamond, EB Garamond, Courier Prime, Orbitron, Share Tech
//! Mono) instead of relying on whatever the host system happens to
//! install. Generated artwork needs no fonts at all — its `<text>`
//! elements are already outlined to paths by `qdo36-artwork`.

use std::path::PathBuf;

/// Registers the bundled font directory with fontconfig.
///
/// Runs before the application activates so the faces are available to
/// the first text layout. A missing directory is non-fatal: the app
/// keeps working with system-font fallbacks.
pub(crate) fn install() {
    smearor_commons_font::install_dir(&bundled_fonts_dir());
}

/// Locates `resources/fonts` — first next to the running executable
/// (installed layout), then relative to the crate (development layout).
fn bundled_fonts_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let candidate = parent.join("resources").join("fonts");
        if candidate.is_dir() {
            return candidate;
        }
    }
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/fonts"))
}
