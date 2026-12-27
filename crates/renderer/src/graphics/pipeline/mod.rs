pub mod back_face_culling;

use rendy3d_maths::vector::vector4::Vector4;

use crate::graphics::{
	attribute::Attribute,
	geometry::{clipping::TriangleClipper, point::AbsoluteScreenCoordinate},
	pipeline::back_face_culling::BackFaceCulling,
};

/// Render pipeline trait
///
/// This is where the vertex and fragment shaders are implemented. The back-face culling strategy is also selected here.
pub trait Pipeline {
	/// Output of vertex shader
	type VsOut: Attribute;
	// Additional input state for the vertex shader
	type VsIn;
	/// Type of fragments emitted by fragment shader
	type Fragment;
	/// Input vertex type
	type Vertex;

	type ClippingStrategy: TriangleClipper<Self::VsOut>;

	/// Vertex shader
	fn vertex(
		&self,
		index: usize,
		vertex: Self::Vertex,
		state: Self::VsIn,
	) -> (Vector4<f64>, Self::VsOut);

	/// Fragment shader
	fn fragment(
		&self,
		position: AbsoluteScreenCoordinate,
		data: <Self::VsOut as Attribute>::ScreenSpace,
	) -> Self::Fragment;

	/// Back-face Culling Mode
	fn backface_culling() -> BackFaceCulling {
		BackFaceCulling::None
	}
}
