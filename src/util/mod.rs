use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension},
};

pub mod image;
pub mod shape;
use crate::prelude::*;
use std::fmt::Display;

pub trait TransformExt {
    /// Creates a `Transform` with x and y values of 0.0. Can be useful for setting a custom z value for z-ordering.
    ///
    /// Recall that the greater the value, the higher up it will be
    fn from_z(z: f32) -> Transform {
        Transform::from_xyz(0., 0., z)
    }

    /// Get the 2D position of the `Transform` in the world.
    ///
    /// Convenience for
    /// ```ignore
    /// self.translation.truncate()
    /// ```
    fn get_2d_pos(&self) -> Vec2;

    /// Gets the y position
    fn y(&self) -> f32;

    /// Gets the x position
    fn x(&self) -> f32;
}

/// util methods that should only apply to Transform and not GlobalTransform
pub trait OnlyTransformExt {
    fn from_vec2(vec2: Vec2) -> Self;
    /// Sets the x and y of `self` to  the x and y of `other`
    fn set_2d_pos_to(&mut self, other: &Self) -> &Self;
    /// Lerps the position to RHS, retaining the current Z value.
    fn lerp_2d(&mut self, rhs: Vec2, s: f32) -> &Self;
    /// Example usage:
    /// ```ignore
    /// transform.ease_2d(target, t, EaseFunction::CubicOut);
    /// transform.ease_2d(target, t, SmoothStepCurve);
    /// ```
    fn ease_2d<C: Curve<f32>>(&mut self, rhs: Vec2, t: f32, ease: C) -> &Self;
    fn ease_2d_from<C: Curve<f32>>(&mut self, start: Vec2, end: Vec2, t: f32, ease: C) -> &Self;
    fn with_z(&mut self, z: f32) -> &Self;
}

impl OnlyTransformExt for Transform {
    fn ease_2d<C: Curve<f32>>(&mut self, rhs: Vec2, t: f32, ease: C) -> &Self {
        self.lerp_2d(rhs, ease.sample_clamped(t))
    }
    fn ease_2d_from<C: Curve<f32>>(&mut self, start: Vec2, end: Vec2, t: f32, ease: C) -> &Self {
        let new_pos = start.lerp(end, ease.sample_clamped(t));
        self.translation.set_xy_from_vec2(new_pos);
        self
    }
    fn lerp_2d(&mut self, rhs: Vec2, s: f32) -> &Self {
        self.translation = self.translation.lerp_2d(rhs, s).extend(self.translation.z);
        self
    }
    fn from_vec2(vec2: Vec2) -> Self {
        Self::from_xyz(vec2.x, vec2.y, 0.)
    }
    fn set_2d_pos_to(&mut self, other: &Self) -> &Self {
        self.translation.x = other.translation.x;
        self.translation.y = other.translation.y;
        self
    }
    fn with_z(&mut self, z: f32) -> &Self {
        self.translation.z = z;
        self
    }
}

impl TransformExt for Transform {
    fn get_2d_pos(&self) -> Vec2 {
        self.translation.truncate()
    }

    fn y(&self) -> f32 {
        self.translation.y
    }

    fn x(&self) -> f32 {
        self.translation.x
    }
}
impl TransformExt for GlobalTransform {
    fn get_2d_pos(&self) -> Vec2 {
        self.translation().truncate()
    }

    fn y(&self) -> f32 {
        self.translation().y
    }

    fn x(&self) -> f32 {
        self.translation().x
    }
}

pub trait Vec3Ext {
    /// Adds the 2D position to this, preserving the z value
    fn add_2d_pos(&mut self, pos: Vec2);
    fn add_to_x(self, val: f32) -> Vec3;
    fn add_to_y(self, val: f32) -> Vec3;
    fn add_to_z(self, val: f32) -> Vec3;
    fn set_xy(&mut self, x: f32, y: f32);
    fn set_xy_from_vec2(&mut self, v: Vec2);
    #[must_use]
    fn lerp_2d(self, rhs: Vec2, s: f32) -> Vec2;
}
impl Vec3Ext for Vec3 {
    fn lerp_2d(self, rhs: Vec2, s: f32) -> Vec2 {
        self.lerp(rhs.extend(0.), s).truncate()
    }

    fn add_2d_pos(&mut self, pos: Vec2) {
        self.x += pos.x;
        self.y += pos.y;
    }

    fn add_to_x(mut self, val: f32) -> Vec3 {
        self.x += val;
        self
    }

    fn add_to_y(mut self, val: f32) -> Vec3 {
        self.y += val;
        self
    }

    fn add_to_z(mut self, val: f32) -> Vec3 {
        self.z += val;
        self
    }

    fn set_xy(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_xy_from_vec2(&mut self, v: Vec2) {
        self.set_xy(v.x, v.y)
    }
}

pub trait Vec2Ext {
    /// Computes the vector from start to target, then clamp that vector to your maximum radius.
    ///
    /// Ex: How the player cursor works in Terraria
    fn clamp_towards(&self, target: Vec2, radius: f32) -> Vec2;
    fn add_to_x(self, val: f32) -> Vec2;
    fn add_to_y(self, val: f32) -> Vec2;
    fn neg_and_pos(val: f32) -> Vec2;
    fn zero(&mut self) -> Self;
    fn using_y<F>(&mut self, f: F) -> &Self
    where
        F: FnMut(f32) -> f32;
}
impl Vec2Ext for Vec2 {
    fn clamp_towards(&self, target: Vec2, radius: f32) -> Vec2 {
        let start = self;
        start + (target - start).clamp_length_max(radius)
    }
    fn add_to_x(mut self, val: f32) -> Vec2 {
        self.x += val;
        self
    }
    fn add_to_y(mut self, val: f32) -> Vec2 {
        self.y += val;
        self
    }
    fn neg_and_pos(val: f32) -> Vec2 {
        vec2(-val, val)
    }
    fn zero(&mut self) -> Self {
        self.x = 0.;
        self.y = 0.;
        *self
    }
    fn using_y<F>(&mut self, mut f: F) -> &Self
    where
        F: FnMut(f32) -> f32,
    {
        let new_y = f(self.y);
        self.y = new_y;
        self
    }
}

pub trait F32Ext {
    /// Creates a `Vec2` with this number as the `x` component and leaves the `y` component at 0
    fn as_vec2_x(&self) -> Vec2;
}
impl F32Ext for f32 {
    fn as_vec2_x(&self) -> Vec2 {
        vec2(*self, 0.)
    }
}

pub trait I32Ext {
    /// Creates an `IVec2` with this number as the `y` component and leaves the `x` component at 0
    fn as_ivec2_y(&self) -> IVec2;
    fn squared(self) -> Self;
}

impl I32Ext for i32 {
    fn as_ivec2_y(&self) -> IVec2 {
        ivec2(0, *self)
    }
    fn squared(self) -> Self {
        self * self
    }
}

pub trait SpriteExt {
    fn flip_x_val(&self) -> f32;
}
impl SpriteExt for Sprite {
    fn flip_x_val(&self) -> f32 {
        if self.flip_x { -1. } else { 1. }
    }
}

pub trait ResultExt<T> {
    /// Will print a tracing warning to the console if an error occurred
    fn warn_if_err(&self);
    fn warn_if_err_or_else<F>(&self, other: F)
    where
        F: FnMut(&T);
}

impl<T, E> ResultExt<T> for Result<T, E>
where
    E: Display,
{
    fn warn_if_err(&self) {
        if let Err(e) = self {
            warn!("{e}")
        }
    }

    fn warn_if_err_or_else<F>(&self, mut other: F)
    where
        F: FnMut(&T),
    {
        match self {
            Ok(result) => other(result),
            Err(e) => warn!("{e}"),
        }
    }
}

pub trait RectExt {
    fn shrink_by_val(&self, val: Vec2) -> Self;
    fn overlaps_with(&self, other: Self) -> bool;
}

impl RectExt for Rect {
    fn shrink_by_val(&self, val: Vec2) -> Self {
        Rect {
            min: self.min + val,
            max: self.max - val,
        }
    }
    fn overlaps_with(&self, other: Self) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
    }
}

pub trait ImageExt {
    fn crop(&self, rect: URect) -> Self;

    /// Converts the image into a flat mask where transparent pixels become 0
    /// and anything else becomes 1
    fn to_flat_mask(&self) -> Vec<u8>;
}

impl ImageExt for Image {
    fn crop(&self, rect: URect) -> Self {
        let image = self;
        let source = image.data.as_ref().unwrap();

        let width = image.width() as usize;
        let crop_width = rect.width() as usize;
        let crop_height = rect.height() as usize;

        // RGBA8
        let bpp = 4;

        let mut data = Vec::with_capacity(crop_width * crop_height * bpp);

        for y in rect.min.y as usize..rect.max.y as usize {
            let start = (y * width + rect.min.x as usize) * bpp;
            let end = start + crop_width * bpp;
            data.extend_from_slice(&source[start..end]);
        }

        Image::new(
            Extent3d {
                width: rect.width(),
                height: rect.height(),
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            image.texture_descriptor.format,
            RenderAssetUsages::default(),
        )
    }

    fn to_flat_mask(&self) -> Vec<u8> {
        let image = self;
        image
            .data
            .as_ref()
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| if pixel[3] == 0 { 0 } else { 1 })
            .collect()
    }
}

pub trait BoolExt {
    fn as_i32(&self) -> i32;
}

impl BoolExt for bool {
    fn as_i32(&self) -> i32 {
        match self {
            true => 1,
            false => 0,
        }
    }
}
