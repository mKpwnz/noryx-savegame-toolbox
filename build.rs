use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/noryx-icon.svg");
    println!("cargo:rerun-if-changed=build.rs");
    let output = PathBuf::from(env::var("OUT_DIR")?);
    let svg = fs::read("assets/noryx-icon.svg")?;
    let tree = resvg::usvg::Tree::from_data(&svg, &resvg::usvg::Options::default())?;
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let mut frames = Vec::with_capacity(sizes.len());
    for size in sizes {
        let mut pixels = resvg::tiny_skia::Pixmap::new(size, size).ok_or("Invalid icon size")?;
        let scale = size as f32 / tree.size().width().max(tree.size().height());
        let x = (size as f32 - tree.size().width() * scale) / 2.;
        let y = (size as f32 - tree.size().height() * scale) / 2.;
        let transform = resvg::tiny_skia::Transform::from_row(scale, 0., 0., scale, x, y);
        resvg::render(&tree, transform, &mut pixels.as_mut());
        frames.push((size, pixels.encode_png()?));
    }
    let mut icon = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut offset = 6 + frames.len() * 16;
    for (size, frame) in &frames {
        icon.extend_from_slice(&[*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        icon.extend_from_slice(&(frame.len() as u32).to_le_bytes());
        icon.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += frame.len();
    }
    for (_, frame) in frames {
        icon.extend_from_slice(&frame);
    }
    let icon_path = output.join("noryx.ico");
    fs::write(&icon_path, icon)?;
    if env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        let version = env::var("CARGO_PKG_VERSION")?;
        let numeric = version.replace('.', ",") + ",0";
        let resource = format!(
            r#"1 ICON "{}"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEOS 0x40004L
FILETYPE 0x1L
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "CompanyName", "NORYX\0"
   VALUE "FileDescription", "NORYX Savegame Toolbox\0"
   VALUE "ProductName", "NORYX Savegame Toolbox\0"
   VALUE "FileVersion", "{version}\0"
   VALUE "ProductVersion", "{version}\0"
   VALUE "OriginalFilename", "noryx-savegame-toolbox.exe\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
            icon_path.to_string_lossy().replace('\\', "/")
        );
        let path = output.join("noryx.rc");
        fs::write(&path, resource)?;
        embed_resource::compile(path, embed_resource::NONE).manifest_required()?;
    }
    Ok(())
}
