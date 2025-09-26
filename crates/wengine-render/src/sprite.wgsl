struct VsIn {
  @location(0) pos: vec2<f32>,
  @location(1) instance_pos: vec2<f32>,
  @location(2) instance_size: vec2<f32>,
  @location(3) instance_color: vec4<f32>,
};

struct VsOut {
  @builtin(position) position: vec4<f32>,
  @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
  var out: VsOut;
  let world = in.instance_pos + in.pos * in.instance_size;
  // instance_pos/size expected normalized 0..1 by CPU
  let ndc = vec2<f32>(world.x, world.y) * 2.0 - vec2<f32>(1.0, 1.0);
  out.position = vec4<f32>(ndc, 0.0, 1.0);
  out.color = in.instance_color;
  return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  return in.color;
}

