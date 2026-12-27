use core::ops::MulAssign;

use crate::maths::{matrices::matrix4::Matrix4, vector::vector3::Vector3};
use derive_more::{Add, Deref, DerefMut, Sub};
use rendy3d_maths::{geometry::bounding_area::BoundingArea2D, traits::float::Float};

use crate::graphics::geometry::point::AbsoluteScreenCoordinate;

/// Coordinates between -1 and 1
#[derive(Deref, DerefMut, Clone, Add, Copy, Sub, Debug)]
pub struct Point<T: Float = f64>(Vector3<T>);

impl<T: Float> Point<T> {
	pub const fn new(x: T, y: T, z: T) -> Self {
		Self(Vector3::new(x, y, z))
	}
	pub fn from_vector(v: Vector3<T>) -> Self {
		Self(v)
	}
	pub fn to_vector(self) -> Vector3<T> {
		Vector3::new(self.x, self.y, self.z)
	}

	pub fn apply(self, transformation: Matrix4<T>) -> Point<T> {
		Point::from_vector(Vector3::from_homogenous(
			transformation * self.to_homogenous(),
		))
	}
}
pub trait IntoPixelCoordinate {
	fn to_pixel_coordinate(self, target_area: BoundingArea2D) -> AbsoluteScreenCoordinate;
}
impl IntoPixelCoordinate for Point<f64> {
	fn to_pixel_coordinate(self, target_area: BoundingArea2D) -> AbsoluteScreenCoordinate {
		let width = target_area.width();
		let height = target_area.height();
		let offset = AbsoluteScreenCoordinate::new(
			target_area.min_x + (width / 2),
			target_area.min_y + (height / 2),
			0.0,
		);
		// clamping here isn't ideal. the fix is to not cull triangles with vertices that we THINK are out of the viewport
		let x = ((offset.x as f64 + self.x * (width as f64) / 2.0) as usize)
			.clamp(target_area.min_x, target_area.max_x - 1);
		let y = ((offset.y as f64 - self.y * (height as f64) / 2.0) as usize)
			.clamp(target_area.min_y, target_area.max_y - 1);
		// println!("({}, {}, {})", x, y, self.z);
		AbsoluteScreenCoordinate::new(x, y, self.z as f32)
	}
}
impl IntoPixelCoordinate for Point<f32> {
	fn to_pixel_coordinate(self, target_area: BoundingArea2D) -> AbsoluteScreenCoordinate {
		let width = target_area.width();
		let height = target_area.height();
		let offset = AbsoluteScreenCoordinate::new(
			target_area.min_x + (width / 2),
			target_area.min_y + (height / 2),
			0.0,
		);
		let x = (offset.x as f32 + self.x * (width as f32) / 2.0) as usize;
		let y = (offset.y as f32 - self.y * (height as f32) / 2.0) as usize;
		// println!("({}, {}, {})", x, y, self.z);
		AbsoluteScreenCoordinate::new(x, y, self.z)
	}
}
impl<T: Float> MulAssign<Matrix4<T>> for Point<T> {
	fn mul_assign(&mut self, rhs: Matrix4<T>) {
		*self = Point::from_vector(Vector3::from_homogenous(rhs * self.to_homogenous()));
	}
}
