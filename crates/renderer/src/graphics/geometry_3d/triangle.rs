use core::ops::MulAssign;

use rendy3d_maths::geometry::triangle::Triangle;

use crate::maths::matrices::matrix4::Matrix4;

use crate::graphics::geometry_3d::point::Point;
pub type Triangle3D = Triangle<Point>;
pub trait Apply {
	fn apply(self, matrix: Matrix4<f64>) -> Self;
}
impl<T> Apply for Triangle<T>
where
	T: MulAssign<Matrix4<f64>>,
{
	fn apply(mut self, matrix: Matrix4<f64>) -> Self {
		self.vertex1 *= matrix.clone();
		self.vertex2 *= matrix.clone();
		self.vertex3 *= matrix;
		self
	}
}
