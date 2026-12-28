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
fn wrap_coord(coord: f32, full_length: u32) -> u32 {
	let x = (coord * full_length as f32).floor() as i32;
	x.rem_euclid(full_length as i32) as u32
}
impl Texture for ImageTexture {
	type Texel = RgbaColour;
	fn get_texel(&self, u: f32, v: f32) -> Self::Texel {
		let (width, height) = self.base.dimensions();
		(*self
			.base
			.get_pixel(wrap_coord(u, width), wrap_coord(v, height)))
		.into()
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
