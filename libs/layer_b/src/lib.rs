use layer_c::fn_c;

pub fn fn_b() {
    println!("layer_b::fn_b has been called and will call layer_c::fn_c");
    fn_c();
}
