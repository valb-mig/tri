fn main() {
    println!("cargo::rerun-if-changed=tri.rc");
    println!("cargo::rerun-if-changed=../../assets/logo/tri.ico");
    #[cfg(windows)]
    embed_resource::compile("tri.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
