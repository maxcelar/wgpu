const array_: array<f32, 2> = array<f32, 2>(1.0f, 2.0f);

fn main_1() {
    var local: array<f32, 2> = array_;

    return;
}

@fragment 
fn main() {
    main_1();
    return;
}
