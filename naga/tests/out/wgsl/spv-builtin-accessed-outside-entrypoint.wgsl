struct gl_PerVertex {
    @builtin(position) gl_Position: vec4<f32>,
    gl_PointSize: f32,
    gl_ClipDistance: array<f32, 1>,
    gl_CullDistance: array<f32, 1>,
}

var<private> unnamed: gl_PerVertex = gl_PerVertex(vec4<f32>(0.0f, 0.0f, 0.0f, 1.0f), 1.0f, array<f32, 1>(), array<f32, 1>());
var<private> gl_VertexIndex_1: i32;

fn builtin_usage_u0028_() {
    let _e9 = gl_VertexIndex_1;
    let _e12 = gl_VertexIndex_1;
    unnamed.gl_Position = vec4<f32>(select(1.0f, -4.0f, (_e9 == 0i)), select(-1.0f, 4.0f, (_e12 == 2i)), 0.0f, 1.0f);
    return;
}

fn main_1() {
    builtin_usage_u0028_();
    return;
}

@vertex 
fn main(@builtin(vertex_index) gl_VertexIndex: u32) -> @builtin(position) vec4<f32> {
    gl_VertexIndex_1 = i32(gl_VertexIndex);
    main_1();
    let _e6 = unnamed.gl_Position.y;
    unnamed.gl_Position.y = -(_e6);
    let _e8 = unnamed.gl_Position;
    return _e8;
}
