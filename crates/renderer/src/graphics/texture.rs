use std::path::Path;

use image::{ImageReader, Rgba, RgbaImage};

use crate::graphics::colour::RgbaColour;
#[derive(Debug)]
pub struct ImageTexture {
	base: RgbaImage,
}
impl ImageTexture {
	pub const fn new(base: RgbaImage) -> Self {
		Self { base }
	}
	pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
		let img = ImageReader::open(path).unwrap().decode().unwrap().into();
		Self::new(img)
	}
}
impl Texture for ImageTexture {
	type Texel = RgbaColour;
	fn get_texel(&self, u: f32, v: f32) -> Self::Texel {
		let (width, height) = self.base.dimensions();
		let x = (width as f32 * u) as u32;
		let y = (height as f32 * v) as u32;
		(*self.base.get_pixel(width - 1 - x % width, height - 1 - (y % height))).into()
	}
}
pub trait Texture {
	type Texel;
	fn get_texel(&self, u: f32, v: f32) -> Self::Texel;
}
impl From<Rgba<u8>> for RgbaColour {
	fn from(value: Rgba<u8>) -> Self {
		let c = value.0;
		RgbaColour::new(c[0], c[1], c[2], c[3])
	}
}
