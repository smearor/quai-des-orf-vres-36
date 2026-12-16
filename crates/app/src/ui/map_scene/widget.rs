//! `MapScene` - the map scene: a `CachedScene` widget plus the
//! scene state, the pose animator and the static-cache policy.
//!
//! The full map rasterizes once into a `MemoryTexture` keyed on
//! (style, layers, params, selection, scale bucket, extent); per
//! frame only the texture-px -> widget-px transform changes - a GPU
//! resample, no re-raster. Gestures and the tangible pose stream
//! ride the transform; the raster refreshes at settle. The anchor
//! marker and the "tower missing" hint draw as a live overlay.

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use cairo::Format;
use cairo::ImageSurface;
use glib::ControlFlow;
use gtk4::prelude::SnapshotExt;
use gtk4::prelude::WidgetExt;
use gtk4::prelude::WidgetExtManual;
use qdo36_map::StationId;
use qdo36_tangibles::AnchorPose;
use qdo36_tangibles::AnchorState;
use qdo36_tangibles::MapScale;
use qdo36_tangibles::MapTransform;
use smearor_commons_buffer::SpareEntry;
use smearor_commons_buffer::Stride;
use smearor_commons_drawing::CachedScene;
use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use tangible_objects_model::DisplayRotation;

use crate::ui::map_scene::PoseAnimator;
use crate::ui::map_scene::RenderParams;
use crate::ui::map_scene::RenderStage;
use crate::ui::map_scene::SceneLayers;
use crate::ui::map_scene::SceneState;
use crate::ui::map_scene::TextureStage;
use crate::ui::map_scene::render_overlay;
use crate::ui::map_scene::render_static;
use crate::ui::style::MapStyle;
use crate::ui::style::PxPos;

/// Snap radius for tap hit-testing, in map millimeters.
const SNAP_RADIUS_MM: f64 = 12.0;

/// The static-content cache key - a change re-rasters the map,
/// immediately when idle and deferred to settle while animating.
#[derive(PartialEq)]
struct CacheKey {
    /// The style renderer.
    style: MapStyle,
    /// The artwork set identity (`Rc` pointer).
    assets: usize,
    /// Which sections draw, and how.
    layers: SceneLayers,
    /// The global display factors.
    params: RenderParams,
    /// The ringed station - its ring is part of the static pass.
    selected: Option<StationId>,
    /// The map identity (`Rc` pointer).
    map: usize,
    /// Table orientation and surface extent - they bake into the
    /// radial label/pin orientation via `center`.
    rotation: DisplayRotation,
    /// The tangible surface extent in mm (zero when unknown).
    surface: (i64, i64),
    /// The bucketed raster scale (texture px per map-mm).
    bucket: f64,
    /// The texture extent in px.
    content: (i32, i32),
}

/// The scene's shared interior - state, animator and cache
/// bookkeeping behind one `Rc` (overlay/tick closures hold `Weak`s).
struct Shared {
    /// The cached-content widget.
    widget: CachedScene,
    /// The current scene state.
    state: RefCell<Option<Rc<SceneState>>>,
    /// Interpolates the rendered anchor pose toward the target in
    /// `state` - survives `update()` replacing the state.
    animator: RefCell<PoseAnimator>,
    /// The key the current content texture was rastered under.
    rastered: RefCell<Option<CacheKey>>,
    /// A key change deferred to the next settle.
    raster_pending: Cell<bool>,
    /// The last seen widget size - a resize re-fits the transform.
    size: Cell<(i32, i32)>,
}

/// The map scene. Cheap to clone - every clone shares the same
/// widget, state and cache bookkeeping.
#[derive(Clone)]
pub struct MapScene {
    shared: Rc<Shared>,
}

impl Default for MapScene {
    fn default() -> Self {
        Self::new()
    }
}

impl MapScene {
    /// Creates the scene: the `CachedScene` widget, the overlay
    /// pass and the frame driver.
    pub fn new() -> Self {
        let shared = Rc::new(Shared {
            widget: CachedScene::new(),
            state: RefCell::new(None),
            animator: RefCell::new(PoseAnimator::new(AnchorState::default_virtual().pose(), Instant::now())),
            rastered: RefCell::new(None),
            raster_pending: Cell::new(false),
            size: Cell::new((0, 0)),
        });
        {
            let weak = Rc::downgrade(&shared);
            shared.widget.set_overlay(move |snapshot, _transform| {
                let Some(shared) = weak.upgrade() else { return };
                let Some(state) = shared.state.borrow().clone() else { return };
                let (width, height) = (shared.widget.width() as f64, shared.widget.height() as f64);
                if width <= 0.0 || height <= 0.0 {
                    return;
                }
                let ctx = snapshot.append_cairo(&gtk4::graphene::Rect::new(0.0, 0.0, width as f32, height as f32));
                let pose = shared.animator.borrow_mut().pose_at(Instant::now());
                render_overlay(&ctx, &state, pose, Pixels::new(width), Pixels::new(height));
            });
        }
        {
            let weak = Rc::downgrade(&shared);
            shared.widget.add_tick_callback(move |_, _| {
                let Some(shared) = weak.upgrade() else {
                    return ControlFlow::Break;
                };
                shared.tick();
                ControlFlow::Continue
            });
        }
        Self { shared }
    }

    /// The scene's widget, for packing and event controllers.
    pub fn widget(&self) -> &CachedScene {
        &self.shared.widget
    }

    /// The widget's allocated width in px.
    pub fn width(&self) -> i32 {
        self.shared.widget.width()
    }

    /// The widget's allocated height in px.
    pub fn height(&self) -> i32 {
        self.shared.widget.height()
    }

    /// Replaces the scene state, retargets the pose animation and
    /// refreshes cache/transform for the frame.
    pub fn update(&self, state: Rc<SceneState>) {
        self.shared.animator.borrow_mut().set_target(state.anchor.pose(), Instant::now());
        *self.shared.state.borrow_mut() = Some(state);
        self.shared.sync_cache();
        self.shared.sync_transform();
        self.shared.widget.queue_draw();
    }

    /// The station nearest to a widget-px tap (snap radius ~12 mm).
    pub fn station_at(&self, state: &SceneState, pos: PxPos) -> Option<StationId> {
        let pose = self.shared.animator.borrow_mut().pose_at(Instant::now());
        let stage = RenderStage::new(state, pose, Pixels::new(self.width() as f64), Pixels::new(self.height() as f64));
        state
            .map
            .nearest_station(stage.to_map(pos))
            .filter(|nearest| nearest.distance.as_f64() <= SNAP_RADIUS_MM)
            .map(|nearest| nearest.station)
    }

    /// The view pan keeping the map point under `from` (widget px)
    /// beneath `to` (widget px) once the map transform becomes
    /// `pose`/`scale` - the centroid anchor for the two-finger
    /// pan/pinch/rotate updates (`from` == `to` pins the rotate
    /// pivot). Computed in state space (the animator's eased pose is
    /// render smoothing only). Keeps the current pan while the fit
    /// has no scale.
    pub fn anchored_pan(&self, state: &SceneState, from: PxPos, to: PxPos, pose: AnchorPose, scale: MapScale) -> Vec2<Millimeters> {
        let stage = RenderStage::new(state, state.anchor.pose(), Pixels::new(self.width() as f64), Pixels::new(self.height() as f64));
        if stage.fit.scale.as_f64() <= 0.0 {
            return state.pan;
        }
        let anchored = stage.to_map(from);
        let transform = MapTransform::new(pose, &state.config, scale);
        let target = stage.fit.unmap(to);
        let shifted = transform.map_to_surface(anchored);
        Vec2::new(target.x - shifted.x, target.y - shifted.y)
    }
}

impl Shared {
    /// Per-frame driver: while the pose animates, push the frame's
    /// transform (GPU resample) and redraw; at settle, run a
    /// deferred re-raster. A widget resize re-fits both.
    fn tick(&self) {
        let (width, height) = (self.widget.width(), self.widget.height());
        if width <= 0 || height <= 0 {
            return;
        }
        if self.size.replace((width, height)) != (width, height) {
            self.sync_transform();
            self.sync_cache();
            return;
        }
        if self.animator.borrow().is_animating() {
            self.sync_transform();
            self.widget.queue_draw();
        } else if self.raster_pending.replace(false) {
            self.sync_cache();
        }
    }

    /// The frame's `RenderStage` at the animator's current pose.
    fn stage(&self) -> Option<(Rc<SceneState>, RenderStage)> {
        let state = self.state.borrow().clone()?;
        let pose = self.animator.borrow_mut().pose_at(Instant::now());
        let stage = RenderStage::new(&state, pose, Pixels::new(self.widget.width() as f64), Pixels::new(self.widget.height() as f64));
        Some((state, stage))
    }

    /// Pushes the live texture-px -> widget-px transform onto the
    /// widget - the whole reason gestures and tangible tracking no
    /// longer raster.
    fn sync_transform(&self) {
        let Some((state, stage)) = self.stage() else { return };
        let bounds = state.map.bounds();
        let origin = Vec2::new(bounds.x_min.as_f64(), bounds.y_min.as_f64());
        let bucket = scale_bucket(stage.raster_px_per_mm());
        self.widget.set_transform(&stage.to_transform(origin, bucket));
    }

    /// Recomputes the cache key at the frame's pose and rasters
    /// when it changed - immediately when idle, deferred to settle
    /// while the animation runs.
    fn sync_cache(&self) {
        let Some((state, stage)) = self.stage() else { return };
        let (key, origin, bucket) = self.cache_key(&state, &stage);
        if self.rastered.borrow().as_ref() == Some(&key) {
            return;
        }
        if self.animator.borrow().is_animating() {
            self.raster_pending.set(true);
            return;
        }
        self.raster(&state, &stage, origin, bucket, key);
    }

    /// The cache key for `stage`'s live fit, plus the matching
    /// texture origin and bucketed raster scale.
    fn cache_key(&self, state: &SceneState, stage: &RenderStage) -> (CacheKey, Vec2<Millimeters>, f64) {
        let bounds = state.map.bounds();
        let origin = Vec2::new(bounds.x_min.as_f64(), bounds.y_min.as_f64());
        let bucket = scale_bucket(stage.raster_px_per_mm());
        let content = (
            (bounds.width().as_f64() * bucket).ceil().max(1.0) as i32,
            (bounds.height().as_f64() * bucket).ceil().max(1.0) as i32,
        );
        let surface = state
            .surface
            .as_ref()
            .map(|surface| (surface.width.as_f64() as i64, surface.height.as_f64() as i64))
            .unwrap_or((0, 0));
        let key = CacheKey {
            style: state.style,
            assets: Rc::as_ptr(&state.assets) as usize,
            layers: state.layers.clone(),
            params: state.params.clone(),
            selected: state.selected,
            map: Rc::as_ptr(&state.map) as usize,
            rotation: state.display_rotation,
            surface,
            bucket,
            content,
        };
        (key, origin, bucket)
    }

    /// Rasters the static pass into the content texture at `key`
    /// and hands it to the widget - the once-per-settle work that
    /// used to run every frame.
    fn raster(&self, state: &SceneState, stage: &RenderStage, origin: Vec2<Millimeters>, bucket: f64, key: CacheKey) {
        let (width, height) = key.content;
        let Ok(surface) = ImageSurface::create(Format::ARgb32, width, height) else {
            return;
        };
        let Ok(ctx) = cairo::Context::new(&surface) else {
            return;
        };
        let texture_stage = TextureStage::new(origin, bucket);
        // The screen center in texture px - radial labels and pins
        // orient toward it, baked into this raster.
        let widget_center = PxPos::from_px(Pixels::new(self.widget.width() as f64 / 2.0), Pixels::new(self.widget.height() as f64 / 2.0));
        let center = texture_stage.to_px(stage.to_map(widget_center));
        render_static(&ctx, state, &texture_stage, Pixels::new(f64::from(width)), Pixels::new(f64::from(height)), center);
        let stride = surface.stride();
        drop(ctx);
        let Ok(data) = surface.take_data() else {
            return;
        };
        self.widget
            .set_content(SpareEntry::new(data, Size::new(width, height)), Stride::new(stride.max(0) as u32));
        *self.rastered.borrow_mut() = Some(key);
    }
}

/// Quantizes a px-per-mm scale into quarter-octave buckets - a
/// <= ~9 % softness bound inside a bucket, so re-rasters only fire
/// on meaningful zoom changes.
fn scale_bucket(px_per_mm: f64) -> f64 {
    2f64.powf((4.0 * px_per_mm.max(1e-6).log2()).round() / 4.0)
}
