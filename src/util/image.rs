use bevy::{image::ImageSampler, render::render_resource::TextureFormat};

use super::*;

pub trait ImageExt {
    fn new_nearest_2d(width: u32, height: u32, pixels: Vec<u8>) -> Image;
}

impl ImageExt for Image {
    fn new_nearest_2d(width: u32, height: u32, pixels: Vec<u8>) -> Image {
        Image {
            sampler: ImageSampler::nearest(),
            ..Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            )
        }
    }
}
