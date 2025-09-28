use layer_b::fn_b;

pub fn fn_a() {
    println!("layer_a::fn_a has been called and will call layer_b::fn_b");
    fn_b();
    //fn_c(); cannot be called without dependency in cargo.toml
    // todo: https://stackoverflow.com/questions/3311774/how-to-convert-existing-non-empty-directory-into-a-git-working-directory-and-pus
}
