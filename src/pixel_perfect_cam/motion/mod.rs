use std::time::Duration;

use crate::movement::{EasingPoints, MovementSet};

use super::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CameraMotionSet;

pub(crate) struct CameraMotionPlugin;

impl Plugin for CameraMotionPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(DoZoomInto::handle)
            .add_systems(Update, zoom_into.in_set(CameraMotionSet))
            .configure_sets(Update, CameraMotionSet.after(MovementSet));
    }
}

/// Tip: use the [`DoZoomInto`] to avoid having to find the camera
/// to put this on
#[derive(Component, Clone, Deref, DerefMut)]
pub struct ZoomInto(pub EasingPoints<f32>);

#[derive(Event)]
pub struct DoZoomInto {
    zoom: ZoomInto,
    for_camera: Option<u32>,
}

impl DoZoomInto {
    pub fn for_only(zoom: ZoomInto) -> Self {
        Self {
            zoom,
            for_camera: None,
        }
    }

    pub fn for_cam(zoom: ZoomInto, idx: u32) -> Self {
        Self {
            zoom,
            for_camera: Some(idx),
        }
    }

    fn handle(event: On<Self>, cams: PixelPerfectCamGetter, mut commands: Commands) {
        let ent = match event.for_camera {
            Some(idx) => cams.with_idx(idx),
            None => cams.only(),
        };
        match ent {
            Ok(ent) => {
                commands.entity(ent).insert(event.zoom.clone());
            }
            Err(err) => warn!("TriggerZoomInto error: {err}"),
        }
    }
}

fn zoom_into(
    mut cams: Query<(&mut CameraZoom, &mut ZoomInto, Entity), With<PixelPerfectCamera>>,
    mut commands: Commands,
    time: Res<Time>,
) {
    for (mut zoom, mut zoom_into, entity) in &mut cams {
        let out = zoom_into.step(&time);
        zoom.0 = out.current;
        if out.is_finished {
            commands.entity(entity).remove::<ZoomInto>();
        }
    }
}

#[derive(SystemParam)]
pub struct CamZoomer<'w, 's> {
    only_zoom: Single<'w, 's, &'static mut CameraZoom, With<PixelPerfectCamera>>,
    commands: Commands<'w, 's>,
}

impl CamZoomer<'_, '_> {
    /// Assumes there is only one camera.
    ///
    /// Triggers a CubicInOut zoom from the current zoom to
    /// the target one
    pub fn basic_zoom(&mut self, to: f32, duration: Duration) {
        self.commands
            .trigger(DoZoomInto::for_only(ZoomInto(EasingPoints::new(
                duration,
                self.only_zoom.0,
                to,
                EaseFunction::CubicInOut,
            ))))
    }

    pub fn add_clamped(&mut self, value: f32, min: f32, max: f32) {
        self.only_zoom.0 = (self.only_zoom.0 + value).clamp(min, max);
    }
}
