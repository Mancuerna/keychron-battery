#[path = "src/icon.rs"]
mod icon;

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("battery.ico");
    let sizes = [16, 20, 24, 32, 48, 64, 128];
    let mut directory = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut frames = Vec::new();
    for size in sizes {
        let bytes = icon::dib(size, icon::Face::Logo);
        directory.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        directory.extend((bytes.len() as u32).to_le_bytes());
        directory.extend(((6 + sizes.len() * 16 + frames.len()) as u32).to_le_bytes());
        frames.extend(bytes);
    }
    directory.extend(frames);
    std::fs::write(&path, directory)?;
    winresource::WindowsResource::new()
        .set("ProductName", "Keychron Battery Tray")
        .set("FileDescription", "Keychron Battery Tray")
        .set_manifest(r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
            <application xmlns="urn:schemas-microsoft-com:asm.v3">
                <windowsSettings>
                    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true</dpiAware>
                </windowsSettings>
            </application>
        </assembly>"#)
        .set_icon(path.to_str().unwrap())
        .compile()
}
