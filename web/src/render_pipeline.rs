use hsv::hsv_to_rgb;
use rendy3d::{
	graphics::{
		attribute::PerspectiveCorrect,
		colour::RgbaColour,
		geometry::{clipping::SutherlandHodgman, point::AbsoluteScreenCoordinate},
		geometry_3d::point::Point,
		interpolate::PerspectiveCorrectInterpolate,
		pipeline::Pipeline,
	},
	maths::{
		matrices::matrix4::Matrix4,
		vector::{vector3::Vector3, vector4::Vector4},
	},
};

pub struct WebDemo;
impl Pipeline for WebDemo {
	type VsOut = PerspectiveCorrect<f64>;
	type VsIn = (f64, f64);
	type Vertex = Point;
	type Fragment = RgbaColour;
	type ClippingStrategy = SutherlandHodgman;

	fn vertex(
		&self,
		_index: usize,
		vertex: Point,
		state: Self::VsIn,
	) -> (Vector4<f64>, Self::VsOut) {
		// Apply transformation & projection matrices
		let (x, aspect_ratio) = state;
		let mat = Matrix4::scale_x(aspect_ratio)
			* Matrix4::translation(Vector3::new(0.0, 0.0, -2.0))
			* Matrix4::rotation_z(x)
			* Matrix4::rotation_y(x)
			* Matrix4::rotation_x(x)
			* Matrix4::scale(0.4);
		let transformed = vertex.apply(mat);
		let clip_space =
			Matrix4::<f64>::new_perspective(1.0, 1.0, 20.0, 0.1) * transformed.to_homogenous();
		(
			clip_space,
			PerspectiveCorrect::new(360.0 * (1.0 - ((transformed.z + 2.7) / 2.6))),
		)
	}
	fn fragment(
		&self,
		_position: AbsoluteScreenCoordinate,
		data: <Self::VsOut as rendy3d::graphics::attribute::Attribute>::ScreenSpace,
	) -> Self::Fragment {
		let hue = data.get();
		let (r, g, b) = hsv_to_rgb(hue.clamp(0.0, 360.0), 1.0, 1.0);
		RgbaColour::new(r, g, b, 255)
	}
	fn backface_culling() -> rendy3d::graphics::pipeline::back_face_culling::BackFaceCulling {
		rendy3d::graphics::pipeline::back_face_culling::BackFaceCulling::None
	}
}
