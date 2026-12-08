use std::env;

fn main() {
    // Embed icon and version info into the Windows binary
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/glyph.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/glyph.ico");
        res.set("FileDescription", "Glyph Terminal");
        res.set("ProductName", "Glyph Terminal");
        res.set("CompanyName", "Maalfer");
        res.compile().expect("failed to compile Windows resources");
    }
}
