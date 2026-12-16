//! `widgets` - the shared building blocks the menu sections use.

use crate::l10n::L10n;

use gtk4::prelude::*;
use gtk4::{Align, Button, Image, Label, Orientation, ToggleButton, Widget};
use smearor_commons_i18n::HasL10nKey;
use smearor_commons_i18n::L10nLoader;
use smearor_commons_i18n::WidgetI18nExt;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use std::cell::RefCell;
use std::rc::Rc;

/// Removes all children of a box (the drawer's single section).
pub(crate) fn clear(box_: &gtk4::Box) {
    while let Some(child) = box_.first_child() {
        box_.remove(&child);
    }
}

/// A bar toggle opening its section inside the inline `drawer`
/// row - unlike a popover, the row lives in the rotated widget
/// tree, so it faces the edge's player too. `build` constructs a
/// fresh section on each open so its controls mirror live state.
pub(crate) fn drawer_button(
    icon: &str,
    tip: impl HasL10nKey,
    l10n: impl L10nLoader,
    drawer: &gtk4::Box,
    open_toggle: &Rc<RefCell<Option<ToggleButton>>>,
    build: impl Fn() -> Widget + 'static,
) -> ToggleButton {
    let button = ToggleButton::builder().icon_name(icon).build();
    button.set_tooltip_i18n(l10n, tip);
    let drawer = drawer.clone();
    let open_toggle = open_toggle.clone();
    button.connect_toggled(move |button| {
        if button.is_active() {
            // Close the previously open section's toggle first -
            // the borrow must end before `set_active` re-enters
            // this handler.
            let prev = open_toggle.borrow_mut().replace(button.clone());
            if let Some(prev) = prev
                && prev != *button
            {
                prev.set_active(false);
            }
            clear(&drawer);
            drawer.append(&build());
            drawer.set_visible(true);
        } else if open_toggle.borrow().as_ref() == Some(button) {
            open_toggle.borrow_mut().take();
            clear(&drawer);
            drawer.set_visible(false);
        }
    });
    button
}

/// A section caption inside an overlay popover.
pub(super) fn menu_heading(l10n: impl L10nLoader, text: impl HasL10nKey) -> Label {
    Label::builder()
        .label(fl!(&l10n, text))
        .halign(Align::Start)
        .css_classes(["heading"])
        .margin_top(4)
        .build()
}

/// Appends a toggle button per option in a linked group - radio
/// semantics with a real touch target; `current` picks the
/// initial selection and `apply` publishes the picked mode.
pub(super) fn mode_radios<T: Copy + PartialEq + HasL10nKey + 'static>(list: &gtk4::Box, l10n: &L10n, current: T, options: &[T], apply: fn(T)) {
    list.add_css_class("linked");
    let mut group: Option<ToggleButton> = None;
    for &mode in options {
        let toggle = ToggleButton::with_label_i18n(l10n, mode);
        toggle.set_active(current == mode);
        if let Some(first) = &group {
            toggle.set_group(Some(first));
        } else {
            group = Some(toggle.clone());
        }
        toggle.connect_toggled(move |toggle| {
            if toggle.is_active() {
                apply(mode);
            }
        });
        list.append(&toggle);
    }
}

/// An icon+text row button inside an overlay popover menu.
pub(super) fn action_row(l10n: impl L10nLoader, icon: &str, text: impl HasL10nKey) -> Button {
    let row = gtk4::Box::builder().orientation(Orientation::Horizontal).spacing(6).build();
    row.append(&Image::from_icon_name(icon));
    row.append(&Label::builder().label(fl!(&l10n, text)).halign(Align::Start).build());
    Button::builder().child(&row).has_frame(false).build()
}
