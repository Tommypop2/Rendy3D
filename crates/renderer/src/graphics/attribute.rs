//! Vertex shader outputs

use core::ops::Mul;

use crate::graphics::interpolate::{Interpolate, PerspectiveCorrectInterpolate, Static};

pub trait Attribute: Interpolate {
	// Goes to the rasterizer
	type ScreenSpace: Interpolate;

	fn to_screen_space(self, w: f64) -> Self::ScreenSpace;
}

/// Type that is linearly interpolated
pub struct Linear<T>(T);
impl<T> Interpolate for Linear<T>
where
	T: Interpolate,
{
	fn interpolate2(a: &Self, b: &Self, x: f32, y: f32) -> Self {
		Self(T::interpolate2(&a.0, &b.0, x, y))
	}
	fn interpolate3(a: &Self, b: &Self, c: &Self, x: f32, y: f32, z: f32) -> Self {
		Self(T::interpolate3(&a.0, &b.0, &c.0, x, y, z))
	}
}
impl<T> Attribute for Linear<T>
where
	T: Interpolate,
{
	type ScreenSpace = T;
	fn to_screen_space(self, _w: f64) -> Self::ScreenSpace {
		self.0
	}
}

/// Type that is perspective-correct interpolated during rasterization (linear during clipping)
#[derive(Clone)]
pub struct PerspectiveCorrect<T>(T);
impl<T> PerspectiveCorrect<T> {
	pub fn new(data: T) -> Self {
		Self(data)
	}
}
impl<T> Interpolate for PerspectiveCorrect<T>
where
	T: Interpolate,
{
	fn interpolate2(a: &Self, b: &Self, x: f32, y: f32) -> Self {
		Self(T::interpolate2(&a.0, &b.0, x, y))
	}
	fn interpolate3(a: &Self, b: &Self, c: &Self, x: f32, y: f32, z: f32) -> Self {
		Self(T::interpolate3(&a.0, &b.0, &c.0, x, y, z))
	}
}
impl<T> Attribute for PerspectiveCorrect<T>
where
	T: Interpolate + Mul<f64, Output = T> + Copy,
{
	type ScreenSpace = PerspectiveCorrectInterpolate<T>;
	fn to_screen_space(self, w: f64) -> Self::ScreenSpace {
		PerspectiveCorrectInterpolate::new(self.0, w)
	}
}

// Impl for Static
impl<T> Attribute for Static<T>
where
	T: Copy,
{
	type ScreenSpace = Self;
	fn to_screen_space(self, _w: f64) -> Self::ScreenSpace {
		self
	}
}
// Tuple Attribute impls
impl<T, U> Attribute for (T, U)
where
	T: Attribute,
	U: Attribute,
{
	type ScreenSpace = (T::ScreenSpace, U::ScreenSpace);
	fn to_screen_space(self, w: f64) -> Self::ScreenSpace {
		let (a, b) = self;
		(a.to_screen_space(w), b.to_screen_space(w))
	}
}

impl<T, U, V> Attribute for (T, U, V)
where
	T: Attribute,
	U: Attribute,
	V: Attribute,
{
	type ScreenSpace = (T::ScreenSpace, U::ScreenSpace, V::ScreenSpace);
	fn to_screen_space(self, w: f64) -> Self::ScreenSpace {
		let (a, b, c) = self;
		(
			a.to_screen_space(w),
			b.to_screen_space(w),
			c.to_screen_space(w),
		)
	}
}
