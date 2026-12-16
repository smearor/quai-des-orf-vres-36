//! `RenderStage` - the transform/pixel plumbing for one render frame.

use gtk4::gsk::Transform;
use qdo36_tangibles::AnchorPose;
use qdo36_tangibles::MapTransform;
use qdo36_tangibles::SurfaceMm;
use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::PixelsPerMm;
use smearor_commons_geometry::Vec2;
use tangible_objects_model::SurfaceFit;

use crate::ui::map_scene::SceneState;
use crate::ui::style::PxPos;

/// Raster-resolution ceiling in px per map-mm: the cached texture
/// spans the whole map bounds - 8 px/mm on a ~600x420 mm board is
/// ~68 MB, the sane upper bound for the zoom range.
const MAX_RASTER_PX_PER_MM: f64 = 8.0;

/// The shared transform/pixel plumbing for one render frame (or one
/// inverse query): `MapTransform` (map-mm -> surface-mm) plus the
/// upstream `SurfaceFit` (surface-mm -> widget-px, incl. display
/// rotation + letterbox).
pub struct RenderStage {
    /// Uniform surface fit: rotation + scale + letterbox offset.
    pub fit: SurfaceFit,
    /// Map-mm -> surface-mm transform.
    transform: MapTransform,
    /// View pan offset in surface-mm (post-transform).
    pan: Vec2<Millimeters>,
}

impl RenderStage {
    /// Builds the stage for `state` at widget size `width`x`height`
    /// (widget px), anchoring at `pose` (the interpolated pose for
    /// this frame).
    pub fn new(state: &SceneState, pose: AnchorPose, width: Pixels, height: Pixels) -> Self {
        let bounds = state.map.bounds();
        let surface = state.surface.unwrap_or_else(|| SurfaceMm {
            width: Millimeters::new(width.as_f64().max(bounds.width().as_f64())),
            height: Millimeters::new(height.as_f64().max(bounds.height().as_f64())),
        });
        Self {
            fit: SurfaceFit::new(Vec2::from_mm(surface.width, surface.height), Vec2::from_px(width, height), state.display_rotation),
            transform: MapTransform::new(pose, &state.config, state.scale),
            pan: state.pan,
        }
    }

    /// map-mm -> widget-px (transform, then the view pan).
    pub fn to_px(&self, pos: Vec2<Millimeters>) -> PxPos {
        let surface = self.transform.map_to_surface(pos);
        self.fit.map(Vec2::new(surface.x + self.pan.x, surface.y + self.pan.y))
    }

    /// Texture raster resolution in px per map-mm: fit scale times
    /// the view zoom, capped - the texture holds the whole map, so
    /// deep zoom must not grow it past a sane memory bound (the
    /// resample blurs past the cap).
    pub fn raster_px_per_mm(&self) -> f64 {
        (self.fit.scale.as_f64() * self.transform.scale.factor()).min(MAX_RASTER_PX_PER_MM)
    }

    /// widget-px -> map-mm (exact inverse of `to_px`).
    pub fn to_map(&self, pos: PxPos) -> Vec2<Millimeters> {
        let surface = self.fit.unmap(pos);
        self.transform.surface_to_map(Vec2::new(surface.x - self.pan.x, surface.y - self.pan.y))
    }

    /// The view pan that puts map position `target` on widget
    /// pixel `point` under the current transform (the `goto_*`
    /// tools' centering math).
    pub fn pan_for(&self, target: Vec2<Millimeters>, point: PxPos) -> Vec2<Millimeters> {
        let surface = self.transform.map_to_surface(target);
        let want = self.fit.unmap(point);
        Vec2::new(want.x - surface.x, want.y - surface.y)
    }

    /// texture-px -> widget-px as a GSK transform for the cached
    /// map: `fit . pan . map-transform . translate(origin) .
    /// scale(1/tex_px_per_mm)` - the texture's pixel (0,0) is
    /// map-mm `origin`. Extracted numerically from `to_px`
    /// (`f(basis) - f(0)` are the columns), so it stays exact
    /// however the pieces compose.
    pub fn to_transform(&self, origin: Vec2<Millimeters>, tex_px_per_mm: f64) -> Transform {
        let point = |x: f64, y: f64| {
            let pos = Vec2::new(origin.x + x / tex_px_per_mm, origin.y + y / tex_px_per_mm);
            self.to_px(pos)
        };
        let origin_px = point(0.0, 0.0);
        let x_step = point(1.0, 0.0);
        let y_step = point(0.0, 1.0);
        Transform::new().matrix_2d(
            (x_step.x - origin_px.x) as f32,
            (x_step.y - origin_px.y) as f32,
            (y_step.x - origin_px.x) as f32,
            (y_step.y - origin_px.y) as f32,
            origin_px.x as f32,
            origin_px.y as f32,
        )
    }
}

/// The cached texture's coordinate mapping: map-mm -> texture-px at
/// the bucketed raster scale, origin at the content bounds - the
/// static side of [`RenderStage`]. The raster draws into texture
/// space, the live [`RenderStage::to_transform`] then resamples the
/// whole texture for pose, pan and fit changes.
pub struct TextureStage {
    /// The texture origin in map-mm (content bounds minimum).
    origin: Vec2<Millimeters>,
    /// The bucketed raster scale (texture px per map-mm).
    px_per_mm: PixelsPerMm,
}

impl TextureStage {
    /// Builds the texture stage for `origin` (map-mm) at
    /// `px_per_mm` (texture px per map-mm).
    pub fn new(origin: Vec2<Millimeters>, px_per_mm: f64) -> Self {
        Self {
            origin,
            px_per_mm: PixelsPerMm::new(px_per_mm),
        }
    }

    /// map-mm -> texture-px.
    pub fn to_px(&self, pos: Vec2<Millimeters>) -> PxPos {
        PxPos::from_px(
            Pixels::new((pos.x - self.origin.x) * self.px_per_mm.as_f64()),
            Pixels::new((pos.y - self.origin.y) * self.px_per_mm.as_f64()),
        )
    }

    /// The raster scale - line widths and dashes in texture px.
    pub fn px_per_mm(&self) -> PixelsPerMm {
        self.px_per_mm
    }
}
