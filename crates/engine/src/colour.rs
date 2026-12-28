use core::ops::Mul;

use derive_more::Add;

use crate::graphics::interpolate::Interpolate;

#[repr(C)]
#[derive(Clone, Debug, Copy, Add)]
pub struct RgbaColour {
	pub red: u8,
	pub green: u8,
	pub blue: u8,
	pub alpha: u8,
}
impl RgbaColour {
	pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
		Self {
			red,
			green,
			blue,
			alpha,
		}
	}
}
impl Default for RgbaColour {
	fn default() -> Self {
		Self::new(255, 255, 255, 255)
	}
}
impl RgbaColour {
	pub const RED: RgbaColour = RgbaColour::new(255, 0, 0, 255);
	pub const GREEN: RgbaColour = RgbaColour::new(0, 255, 0, 255);
	pub const TEAL: RgbaColour = RgbaColour::new(0, 128, 128, 255);
	pub const CYAN: RgbaColour = RgbaColour::new(0, 255, 255, 255);
	pub const BLUE: RgbaColour = RgbaColour::new(0, 0, 255, 255);
	pub const PURPLE: RgbaColour = RgbaColour::new(138, 43, 226, 255);
	pub const WHITE: RgbaColour = RgbaColour::new(255, 255, 255, 255);
	pub const BLACK: RgbaColour = RgbaColour::new(0, 0, 0, 0);
	pub const COLOURS: &[RgbaColour] = &[
		RgbaColour::RED,
		RgbaColour::GREEN,
		RgbaColour::TEAL,
		RgbaColour::CYAN,
		RgbaColour::BLUE,
		RgbaColour::PURPLE,
		RgbaColour::WHITE,
	];
}
impl Interpolate for RgbaColour {
	fn interpolate3(a: &Self, b: &Self, c: &Self, x: f32, y: f32, z: f32) -> Self {
		RgbaColour::new(
			(a.red as f32 * x + b.red as f32 * y + c.red as f32 * z) as u8,
			(a.green as f32 * x + b.green as f32 * y + c.green as f32 * z) as u8,
			(a.blue as f32 * x + b.blue as f32 * y + c.blue as f32 * z) as u8,
			(a.alpha as f32 * x + b.alpha as f32 * y + c.alpha as f32 * z) as u8,
		)
	}
	fn interpolate2(a: &Self, b: &Self, x: f32, y: f32) -> Self {
		*a * x + *b * y
	}
}

impl Mul<f64> for RgbaColour {
	type Output = Self;
	fn mul(self, rhs: f64) -> Self::Output {
		RgbaColour::new(
			(self.red as f64 * rhs) as u8,
			(self.green as f64 * rhs) as u8,
			(self.blue as f64 * rhs) as u8,
			(self.alpha as f64) as u8,
		)
	}
}
impl Mul<f32> for RgbaColour {
	type Output = Self;
	fn mul(self, rhs: f32) -> Self::Output {
		RgbaColour::new(
			(self.red as f32 * rhs) as u8,
			(self.green as f32 * rhs) as u8,
			(self.blue as f32 * rhs) as u8,
			(self.alpha as f32) as u8,
		)
	}
}

/// Transmuts an &mut [u8] buffer to &mut [RgbaColour]
#[inline]
pub const fn frame_pixels(frame: &mut [u8]) -> &mut [RgbaColour] {
	// SAFETY: Format for each pixel matches the layout of the `Colour` struct (and is 4 bytes)
	// mem::transmute doesn't work here as it doesn't adjust the length of the slice, even though it is transmuted into a 2D array (so the length reduces)

	// (unsafe {
	// 	let ptr = frame as *mut [u8];
	// 	let casted = ptr as *mut [[Colour; WIDTH as usize]; HEIGHT as usize];
	// 	&mut *casted
	// }) as _

	// unsafe { &mut *(frame as *mut [u8] as *mut [Colour]) }
	unsafe { core::slice::from_raw_parts_mut(frame as *mut [u8] as *mut RgbaColour, frame.len() / 4) }
}
