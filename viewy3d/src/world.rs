use std::time::SystemTime;

use rendy3d::{
	camera::Camera, colour::RgbaColour, graphics::{
		attribute::PerspectiveCorrect, geometry::{clipping::SutherlandHodgman, point::AbsoluteScreenCoordinate}, geometry_3d::point::Point, pipeline::Pipeline, screen::Screen,
	}, maths::{geometry::triangle::Triangle, matrices::matrix4::Matrix4, vector::{vector3::Vector3, vector4::Vector4}}, mesh::{indexed::IndexedMesh, vertices::{NormalVertex, Vertex}}, render::render,
};

/// Contains a mesh, and its world-space transformation
pub struct Object {
	pub mesh: IndexedMesh<Vertex, usize>,
	pub transformation: Matrix4<f64>,
}
impl Object {
	pub const fn new(mesh: IndexedMesh<Vertex, usize>, transformation: Matrix4<f64>) -> Self {
		Self {
			mesh,
			transformation,
		}
	}
	pub fn set_transformation(&mut self, transformation: Matrix4<f64>) {
		self.transformation = transformation
	}
}

pub struct World {
	pub cameras: Vec<Camera>,
	pub objects: Vec<Object>,
}

impl World {
	pub fn new(cameras: Vec<Camera>, objects: Vec<Object>) -> Self {
		Self { objects, cameras }
	}

	pub fn draw(&mut self, screen: &mut Screen<RgbaColour>) {
		let _x: std::time::Duration = SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap();
		let base_transform = Matrix4::scale(0.01);
		// * Matrix4::rotation_z(x.as_secs_f64())
		// * Matrix4::rotation_y(x.as_secs_f64())
		// * Matrix4::rotation_x(x.as_secs_f64());

		for object in &self.objects {
			for camera in &mut self.cameras {
				let transform = Matrix4::scale_x(
					camera.viewport.area.height() as f64 / camera.viewport.area.width() as f64,
				) * camera.view()
					* base_transform.clone();
				render(
					object.mesh.triangles().map(|t| {
						let a = t.vertex2.position - t.vertex1.position;
						let b = t.vertex3.position - t.vertex1.position;
						// Calculate normal
						let normal = b.cross_with(&a).normalized();
						// println!("Normal {:?}", normal);
						let v0 = NormalVertex::new(t.vertex1.position, normal);
						let v1 = NormalVertex::new(t.vertex2.position, normal);
						let v2 = NormalVertex::new(t.vertex3.position, normal);
						Triangle::new(v0, v1, v2)
					}),
					&mut CoolShaders {
						light_direction: Vector3::new(0.0, -0.2, -1.0),
					},
					&mut camera.viewport.target(screen),
					(transform, camera.projection.clone()),
				);
				// render_mesh(
				// 	&mut camera.viewport.target(screen),
				// 	&object.mesh,
				// 	transform,
				// 	camera.projection.clone(),
				// 	&mut CoolShaders {
				// 		light_direction: Vector3::new(0.0, 0.0, 1.0),
				// 	},
				// );
			}
		}
	}
}
#[derive(Clone)]
struct CoolShaders {
	light_direction: Vector3<f64>,
}
impl Pipeline for CoolShaders {
	type Fragment = RgbaColour;
	type VsOut = PerspectiveCorrect<RgbaColour>;
	type VsIn = (Matrix4<f64>, Matrix4<f64>);
	type Vertex = NormalVertex;
	type ClippingStrategy = SutherlandHodgman;

	fn vertex(
		&self,
		_index: usize,
		mut vertex: Self::Vertex,
		state: Self::VsIn,
	) -> (Vector4<f64>, Self::VsOut) {
		vertex.position *= state.0;
		let intensity = vertex.normal.dot_with(&self.light_direction);
		// println!("{intensity}");
		let val = (255.0 * intensity * 100.0) as u8;
		// let val = 200;
		let c = RgbaColour::new(val, val, val, 0xff);
		(state.1 * vertex.position.to_homogenous(), PerspectiveCorrect::new(c))
	}
	fn fragment(
			&self,
			_position: AbsoluteScreenCoordinate,
			data: <Self::VsOut as rendy3d::graphics::attribute::Attribute>::ScreenSpace,
		) -> Self::Fragment
	{
			data.get()
	}
}
