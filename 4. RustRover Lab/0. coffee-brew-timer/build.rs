fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("FileDescription", "Pour-Over Brew Assistant")
            .set("ProductName", "Pour-Over Brew Assistant")
            .compile()
            .expect("failed to embed icon");
    }
}
