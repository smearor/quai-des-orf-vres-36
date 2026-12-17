//! The Quai des Orfèvres 36 font palette.
//!
//! The game's seven bundled OFL families - Patrick Hand, Comic Neue,
//! Cormorant Garamond, EB Garamond, Courier Prime, Orbitron and Share
//! Tech Mono - composed into [`QDO36_FONTS`]. `qdo36` installs the
//! set into the app font cache for fontconfig/Pango; `qdo36-artwork`
//! extracts it where its `fontdb` outlines SVG text.

use smearor_commons_font::EmbeddedFonts;

/// The whole Quai des Orfèvres 36 font palette.
pub const QDO36_FONTS: EmbeddedFonts = EmbeddedFonts::new(&[
    comic_neue::COMIC_NEUE_REGULAR,
    comic_neue::COMIC_NEUE_BOLD,
    cormorant_garamond::CORMORANT_GARAMOND_MEDIUM,
    cormorant_garamond::CORMORANT_GARAMOND_BOLD,
    courier_prime::COURIER_PRIME_REGULAR,
    courier_prime::COURIER_PRIME_BOLD,
    ebgaramond::EB_GARAMOND_REGULAR,
    ebgaramond::EB_GARAMOND_BOLD,
    orbitron::ORBITRON_MEDIUM,
    orbitron::ORBITRON_BOLD,
    orbitron::ORBITRON_BLACK,
    patrick_hand::PATRICK_HAND_REGULAR,
    share_tech_mono::SHARE_TECH_MONO_REGULAR,
]);
