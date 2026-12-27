use crate::{
	matrices::{matrix2::Matrix2, matrix4::Matrix4},
	traits::{num::Num, signed::Signed},
	vector::vector4::Vector4,
};

pub struct Quarternion<T>(Vector4<T>);
impl<T> Quarternion<T> {
	pub fn new(x: T, y: T, z: T, w: T) -> Self {
		Self(Vector4::new(x, y, z, w))
	}
	pub fn from_vector(v: Vector4<T>) -> Self {
		Self(v)
	}
}
impl<T> Quarternion<T>
where
	T: Signed,
{
	fn lhs_matrix(&self) -> Matrix4<T> {
		let q = &self.0;
		Matrix4::new(
			Vector4::new(q.w, -q.z, q.y, -q.x),
			Vector4::new(q.z, q.w, -q.x, -q.y),
			Vector4::new(-q.y, q.x, q.w, -q.z),
			Vector4::new(q.x, q.y, q.z, q.w),
		)
	}
	fn rhs_matrix(&self) -> Matrix4<T> {
		let q = &self.0;
		Matrix4::new(
			Vector4::new(q.w, -q.z, q.y, q.x),
			Vector4::new(q.z, q.w, -q.x, q.y),
			Vector4::new(-q.y, q.x, q.w, q.z),
			Vector4::new(-q.x, -q.y, -q.z, q.w),
		)
	}
	pub fn to_matrix(self) -> Matrix4<T> {
		self.lhs_matrix() * self.rhs_matrix()
	}
}
