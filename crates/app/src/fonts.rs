//! Bundled font registration for the GTK frontend.
//!
//! [`QDO36_FONTS`] - the OFL faces from the font crates - are
//! extracted into the app font cache and registered with the
//! process fontconfig at startup, so Pango text (Fluent labels, HUD,
//! overlays) resolves the bundled families instead of relying on
//! whatever the host system happens to install. Generated artwork
//! needs no fonts at all - its `<text>` elements are already
//! outlined to paths by `qdo36-artwork`.

use qdo36_fonts::QDO36_FONTS;

/// Extracts the bundled fonts into `~/.cache/qdo36/fonts` and
/// registers them with fontconfig.
///
/// Runs before the application activates so the faces are available
/// to the first text layout. Failure is non-fatal: the app keeps
/// working with system-font fallbacks.
pub(crate) fn install() {
    QDO36_FONTS.install_app("qdo36");
}
