use super::*;

#[derive(SystemParam)]
pub struct PixelPerfectCamGetter<'w, 's> {
    cameras: Query<'w, 's, (Entity, Option<&'static ScreenIndex>), With<PixelPerfectCamera>>,
}

impl PixelPerfectCamGetter<'_, '_> {
    /// The only camera. Fails when there are zero or several.
    pub fn only(&self) -> Result<Entity, CameraLookupError> {
        let mut iter = self.cameras.iter();
        let Some((entity, _)) = iter.next() else {
            return Err(CameraLookupError::Missing);
        };
        if iter.next().is_some() {
            let found = 2 + iter.count();
            return Err(CameraLookupError::NotExactlyOne { found });
        }
        Ok(entity)
    }

    /// Gives you the camera with this idx
    pub fn with_idx(&self, idx: u32) -> Result<Entity, CameraLookupError> {
        for (entity, sc_idx) in self.cameras {
            let Some(sc_idx) = sc_idx else {
                continue;
            };
            if sc_idx.0 == idx {
                return Ok(entity);
            };
        }
        Err(CameraLookupError::Missing)
    }
}
