//! `tools` - the tools drawer's screenshot actions.

use crate::l10n::L10n;
use crate::labels::Labels;
use crate::mcp_bridge;
use crate::ui::map_scene::controls::widgets::action_button;
use gtk4::Orientation;
use gtk4::prelude::*;
use tracing::debug;

/// The tools drawer content: screenshot actions - the full window
/// straight away, or an armed drag for the area selection.
pub(crate) fn tools_list(l10n: &L10n) -> gtk4::Box {
    let list = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let shot_all = action_button(l10n, qdo36_icons::icon_names::QDO_CAMERA_SYMBOLIC, Labels::ControlsShotAll);
    shot_all.connect_clicked(move |_| {
        debug!("tools menu: take-screenshot clicked");
        // Schedules on after-paint: the menu toggle just
        // invalidated the window's cached render node.
        mcp_bridge::save_shot(None);
    });
    list.append(&shot_all);
    let shot_area = action_button(l10n, qdo36_icons::icon_names::QDO_CROP_SYMBOLIC, Labels::ControlsShotArea);
    shot_area.connect_clicked(move |_| {
        debug!("tools menu: select-area clicked, arming");
        mcp_bridge::arm_area_shot();
    });
    list.append(&shot_area);
    list
}
