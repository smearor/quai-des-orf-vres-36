//! `Labels` - every i18n key used in the UI, as typed variants
//! resolving through `HasL10nKey`.

smearor_commons_i18n::l10n_keys! {
    /// The i18n message keys of the UI strings (see `i18n/en/main.ftl`).
    /// Variant-specific keys of domain enums live on the types'
    /// `HasL10nKey` impls instead (`LabelMode`, `HouseMode`,
    /// `LayerGroup`).
    pub(crate) enum Labels {
        AppTitle = "app-title",
        ContinueWithoutTower = "continue-without-tower",
        ControlsDistricts = "controls-districts",
        ControlsHouses = "controls-houses",
        ControlsLabels = "controls-labels",
        ControlsLandmarks = "controls-landmarks",
        ControlsLayers = "controls-layers",
        ControlsMenu = "controls-menu",
        ControlsOrientation = "controls-orientation",
        ControlsParks = "controls-parks",
        ControlsQuit = "controls-quit",
        ControlsShotAll = "controls-shot-all",
        ControlsShotArea = "controls-shot-area",
        ControlsStyle = "controls-style",
        ControlsTools = "controls-tools",
        DaemonConnecting = "daemon-connecting",
        DaemonReady = "daemon-ready",
        DaemonUnreachable = "daemon-unreachable",
        PlaceTower = "place-tower",
        TowerMissing = "tower-missing",
    }
}

impl Labels {
    /// Every declared variant - the `l10n` test iterates it against
    /// the Fluent catalogs so a key typo fails at test time.
    #[cfg(test)]
    pub(crate) const ALL: &[Labels] = &[
        Self::AppTitle,
        Self::ContinueWithoutTower,
        Self::ControlsDistricts,
        Self::ControlsHouses,
        Self::ControlsLabels,
        Self::ControlsLandmarks,
        Self::ControlsLayers,
        Self::ControlsMenu,
        Self::ControlsOrientation,
        Self::ControlsParks,
        Self::ControlsQuit,
        Self::ControlsShotAll,
        Self::ControlsShotArea,
        Self::ControlsStyle,
        Self::ControlsTools,
        Self::DaemonConnecting,
        Self::DaemonReady,
        Self::DaemonUnreachable,
        Self::PlaceTower,
        Self::TowerMissing,
    ];
}
