fn main_1() {
    var splat: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1.0f, 0.0f), vec2<f32>(0.0f, 1.0f));
    var normal: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1.0f, 1.0f), vec2<f32>(2.0f, 2.0f));
    var from_matrix: mat2x4<f32> = mat2x4<f32>(vec4<f32>(1.0f, 0.0f, 0.0f, 0.0f), vec4<f32>(0.0f, 1.0f, 0.0f, 0.0f));
    var a: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1.0f, 2.0f), vec2<f32>(3.0f, 4.0f));
    var b: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1.0f, 2.0f), vec2<f32>(3.0f, 4.0f));
    var c: mat3x3<f32> = mat3x3<f32>(vec3<f32>(1.0f, 2.0f, 3.0f), vec3<f32>(1.0f, 1.0f, 1.0f), vec3<f32>(1.0f, 1.0f, 1.0f));
    var d: mat3x3<f32> = mat3x3<f32>(vec3<f32>(2.0f, 2.0f, 1.0f), vec3<f32>(1.0f, 1.0f, 1.0f), vec3<f32>(1.0f, 1.0f, 1.0f));
    var e: mat4x4<f32> = mat4x4<f32>(vec4<f32>(2.0f, 2.0f, 1.0f, 1.0f), vec4<f32>(1.0f, 1.0f, 2.0f, 2.0f), vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f), vec4<f32>(1.0f, 1.0f, 1.0f, 1.0f));

    return;
}

@fragment 
fn main() {
    main_1();
    return;
}
