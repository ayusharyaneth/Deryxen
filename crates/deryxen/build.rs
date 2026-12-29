fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("deryxen.rc", embed_resource::NONE);
    }
    println!("cargo:rerun-if-changed=deryxen.rc");
    println!("cargo:rerun-if-changed=deryxen.exe.manifest");
    println!("cargo:rerun-if-changed=assets/deryxen.ico");
}
