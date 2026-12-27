use rendy3d_maths::{
	geometry::triangle::Triangle, matrices::matrix2::Matrix2, vector::vector2::Vector2,
};

use crate::graphics::{
	attribute::Attribute, geometry::point::AbsoluteScreenCoordinate, interpolate::Interpolate, pipeline::{Pipeline, back_face_culling::BackFaceCulling}, rasterizer::Rasterizer, target::Target,
};

const fn absolute_screen_coordinate_to_2d_vec(p: AbsoluteScreenCoordinate) -> Vector2<i32> {
	Vector2::new(p.x as i32, p.y as i32)
}

pub struct TriangleRasterizer;
impl<U> Rasterizer<Triangle<(AbsoluteScreenCoordinate, U::ScreenSpace)>, U> for TriangleRasterizer
where
	U: Attribute,
{
	#[inline]
	fn draw<T: Target, P: Pipeline<Fragment = T::Item, VsOut = U>>(
		target: &mut T,
		pipeline: &mut P,
		item: Triangle<(AbsoluteScreenCoordinate, U::ScreenSpace)>,
	) {
		let shape = Triangle::new(item.vertex1.0, item.vertex2.0, item.vertex3.0);
		if !(target.contains_point(shape.vertex1)
			|| target.contains_point(shape.vertex2)
			|| target.contains_point(shape.vertex3))
		{
			return;
		}
		let v0 = absolute_screen_coordinate_to_2d_vec(shape.vertex1);
		let v1 = absolute_screen_coordinate_to_2d_vec(shape.vertex2);
		let v2 = absolute_screen_coordinate_to_2d_vec(shape.vertex3);
		let t2 = Triangle::new(v0, v1, v2);
		let bounding_area = t2.bounding_area();
		let abc = t2.signed_doubled_area();
		if match P::backface_culling() {
			BackFaceCulling::CullClockwise => abc >= 0,
			BackFaceCulling::CullAnticlockwise => abc <= 0,
			BackFaceCulling::None => abc == 0,
		} {
			return;
		}
		// Flip sign if abc is -ve and then take abc as abs(abc).
		// This means we retain the -ve but keeping abc +ve
		let mat = Matrix2::new(v1 - v0, v2 - v0).adjugate() * abc.signum();
		let abc = abc.abs();
		let denom = abc as f32;
		let test_range = 0..=abc;
		// Iterate over all pixels that could possibly contain the triangle
		// TODO: when we leave the triangle, we can break out of the x loop
		// and not consider the rest of the pixels in the row
		for y in bounding_area.min_y..=bounding_area.max_y {
			for x in bounding_area.min_x..=bounding_area.max_x {
				let Vector2 { x: l0, y: l1 } = mat * (Vector2::new(x as i32, y as i32) - v0);
				let l2 = abc - l0 - l1;

				// Don't draw point if it's outside the triangle
				if !(test_range.contains(&l0)
					&& test_range.contains(&l1)
					&& test_range.contains(&l2))
				{
					// If we've just left the triangle, we don't need to check any other pixels
					continue;
				}
				let denom_reciprocal = 1.0 / denom;
				// Divide by the denominator
				let l0_f32 = l0 as f32 * denom_reciprocal;
				let l1_f32 = l1 as f32 * denom_reciprocal;
				// We can avoid a third division here and just do subtractions
				let l2_f32 = 1.0 - l0_f32 - l1_f32;
				// Interpolate Z
				let z =
					shape.vertex1.z * l2_f32 + shape.vertex2.z * l0_f32 + shape.vertex3.z * l1_f32;
				let p = AbsoluteScreenCoordinate::new(x, y, z);
				// Depth test
				if target.point_below_z_buffer(p) {
					continue;
				}
				let out = <P::VsOut as Attribute>::ScreenSpace::interpolate3(
					&item.vertex1.1,
					&item.vertex2.1,
					&item.vertex3.1,
					l2_f32,
					l0_f32,
					l1_f32,
				);
				let colour = pipeline.fragment(p, out);
				// Record point in depth buffer and draw
				target.set_z_in_z_buffer(p);
				target.draw_point(p, colour);
			}
		}
	}
}
