# Rendy3D

A software renderer written from scratch in Rust.
It is being built for learning purposes so performance and features are likely not great

## Features

- Custom shaders (inspired by [euc](https://github.com/zesterer/euc))
- WASM support (see <https://tommypop2.github.io/Rendy3D/>)
- `no_std` support (can be used in embedded environments)
- Flexible mesh formats (can render anything that implements an `Iterator` that returns triangles)
- Triangle clipping

## Showcase

### Rendering an actual 3D model with Textures and Lighting

[https://github.com/user-attachments/assets/](https://github.com/user-attachments/assets/3e8a0b58-f9b4-49cf-9672-d147db0b072e)

### Rendering a rotating Cube with a shader that colours based on depth

[https://github.com/user-attachments/assets/](https://github.com/user-attachments/assets/34fde001-1c68-40ae-ac60-7873f9fbe5a0)

### Rendering on an Embedded System (RP2040) with a custom VGA Driver

[https://github.com/user-attachments/assets/](https://github.com/user-attachments/assets/0deef180-6801-478d-8345-0f5706f26dcd)

## API Docs

More detailed docs are available by generating the docs with `cargo doc --open` in the desired library. The docs here are just to give an idea of the API shape and capabilities.

### Defining a Pipeline

This is where the majority of the user-space code is written. The pipeline defines a few things:

- Vertex and Fragment shaders
- Input and Output types for these shaders (e.g fragment type, vertex type)
- Clipping Strategy - the algorithm used for clipping triangles outside the viewport
- Backface culling strategy

Here's the implementation for the shader at [the web demo](https://tommypop2.github.io/Rendy3D/) with comments explaining each part:

```rust
pub struct WebDemo; // If you need to store any data while rendering (e.g last fragment value to compute derivatives for mipmapping etc..), they can be placed in this struct and accessed from the shaders
impl Pipeline for WebDemo {
  type VsOut = PerspectiveCorrectInterpolate<f64>; // Vertex shader output type. Wrapping in `PerspectiveCorrectInterpolate` interpolates the result by combining the values at each vertex
  type VsIn = (f64, f64); // State input for the vertex shader. Provided when the render function is called
  type Vertex = Point;
  type Fragment = Colour; // Type of the buffer that we're rendering into. This allows for rendering in embedded contexts where there is only 1-bit or 4-bit colour for example
  type ClippingStrategy = SutherlandHodgman; // Sets the strategy for clipping triangles outside the viewport. Sutherland Hodgman is a popular (and relatively simple) algorithm

  // Vertex shader - applied to every vertex
  // Returns the transformed vertex, as well as any data needed by the fragment shader
  fn vertex(&self, _index: usize, vertex: Point, state: Self::VsIn) -> (Point, Self::VsOut) {
    // Apply transformation & projection matrices
    // The transformation matrix scales the object to fit nicely in the viewport (resizes and compensates for the aspect ratio) and rotates it
    // The projection matrix translates the vertices from 3D-space to the 2D plane of the display
    let (x, aspect_ratio) = state;
    let mat = Matrix4::scale_x(aspect_ratio)
      * Matrix4::translation(Vector3::new(0.0, 0.0, -2.0))
      * Matrix4::rotation_z(x)
      * Matrix4::rotation_y(x)
      * Matrix4::rotation_x(x)
      * Matrix4::scale(0.4);
    let vertex = vertex.apply(mat);
    (
      vertex.apply(Matrix4::new_perspective(1.0, 1.0, 20.0, 0.1)),
      PerspectiveCorrectInterpolate::new(360.0 * (1.0 - ((vertex.z + 2.8) / 3.0)), vertex.z),
    )
  }
  // Fragment shader - applied to every pixel within the triangle
  // Takes the output of the vertex shader as its input, which is optionally interpolated
  fn fragment(&self, _pos: AbsoluteScreenCoordinate, data: Self::VsOut) -> Self::Fragment {
    let hue = data.get();
    let (r, g, b) = hsv_to_rgb(hue.clamp(0.0, 360.0), 1.0, 1.0);
    Colour::new(r, g, b, 255)
  }
  // Function to set the backface culling strategy (not rendering triangles that aren't visible)
  fn backface_culling() -> rendy3d::graphics::pipeline::back_face_culling::BackFaceCulling {
    rendy3d::graphics::pipeline::back_face_culling::BackFaceCulling::None // No backface culling -> all triangles rendered (even ones we can't see)
  }
}
```

## TODO

- [x] Move application of the projection matrices into the shader
- [ ] Optimize triangle clipping (maybe do XY clipping in 2D on integer coordinates)
- [ ] Multithreading
- [ ] Shadows
- [ ] Accessing rate of change of interpolated values in the shader (allows for texture mipmapping)
- [ ] Decide on `Rasterizer` vs `Draw` trait - `Rasterizer` technically more flexible but requires creating a new struct. Could this just be solved by implementing draw on a newtype wrapper?

## Future Ideas

Experiment with shader composition (implementing a shader on top of an existing shader). This would allow for "pre-built" shaders that could do things like handle perspective rendering

Maybe a new crate for a more fully-featured engine?

Possibly seperate into renderer (literally just drawing triangles), rendering engine(cameras, shadows, mesh rendering), game engine(inputs, collisions, nicer transformation handling, etc...). The current `renderer` crate currently handles the first 2

## Game Engine Notes

See unity/godot for inspiration. The line between rendering engine and game engine can be a bit blurry. e.g should the camera/shadows be a feature in the renderer, or should the renderer render from one direction only & have the game engine itself handle cameras & rendering from different perspectives for shadows. Shadows are sort of a renderer job but cameras are an engine concern but the cameras are needed for shadows.

- Objects with transformations natively (no need to manipulate triangle arrays)
- Maybe collisions?
- Profiling tools (fps monitoring at a minimum)
- Input handling/event loop
- Renderer agnostic would be really cool (euc | some opengl/vulkan renderer)

Can test both with rubiks cube & mars lander project maybe? -> Maybe do rubiks renderer first and copy any useful abstractions into the engine

## Useful Resources

- <https://trenki2.github.io/blog/2017/06/06/developing-a-software-renderer-part1/>
- <https://elijahpotter.dev/articles/building_a_software_render_engine_from_scratch>
- <https://github.com/ssloy/tinyrenderer/wiki/Lesson-0:-getting-started>
- <https://lisyarus.github.io/blog/posts/implementing-a-tiny-cpu-rasterizer-part-1.html>
- <https://www.gabrielgambetta.com/computer-graphics-from-scratch>
- <https://terathon.com/blog/transforming-normals.html>
- <https://andrewkchan.dev/posts/perspective-interpolation.html>
- <https://songho.ca/opengl/gl_projectionmatrix.html>
