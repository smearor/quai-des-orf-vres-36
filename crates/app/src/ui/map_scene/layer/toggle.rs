//! `LayerToggle` - one toggle button of the overlay menu.

use crate::ui::map_scene::LayerName;

/// A named layer switch: the toggle caption, the boxed mutator
/// applied on toggle and the initial toggle state read from the
/// live `SceneLayers`.
pub struct LayerToggle {
    /// Toggle caption (layer name).
    pub label: LayerName,
    /// The layer mutation applied when the toggle flips.
    pub toggle: Box<dyn Fn(bool)>,
    /// Initial toggle state (current layer visibility).
    pub active: bool,
}
