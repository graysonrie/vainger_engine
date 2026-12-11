use std::time::Duration;

use crate::movement::MovementSet;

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
#[derive(Component, Clone)]
pub struct ZoomInto {
    start_zoom: f32,
    end_zoom: f32,
    duration: f32,
    elapsed: f32,
    ease: EaseFunction,
}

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

impl ZoomInto {
    pub fn new(start_zoom: f32, end_zoom: f32, duration: Duration, ease: EaseFunction) -> Self {
        Self {
            start_zoom,
            end_zoom,
            duration: duration.as_secs_f32(),
            elapsed: 0.,
            ease,
        }
    }
}

fn zoom_into(
    mut cams: Query<(&mut CameraZoom, &ZoomInto), With<PixelPerfectCamera>>,
    mut commands: Commands,
    time: Res<Time>,
) {
  for (mut zoom, zoom_into) in &mut cams {
    zoom.0 = zoom_into.

  }
}
