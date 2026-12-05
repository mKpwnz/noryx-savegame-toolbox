use std::{fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).take(4).collect();
    if args.len() != 3 {
        return Err("Use ROOT TARGET OUTPUT".into());
    }
    let root = PathBuf::from(&args[0]);
    let output = Command::new("cargo")
        .current_dir(&root)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--filter-platform",
            &args[1],
        ])
        .output()?;
    if !output.status.success() || output.stdout.len() > 16 * 1024 * 1024 {
        return Err("Dependency metadata failed or exceeded its limit".into());
    }
    let data: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let packages = data["packages"].as_array().ok_or("Missing packages")?;
    if packages.len() > 1024 {
        return Err("Too many dependencies".into());
    }
    let mut result = fs::read_to_string(root.join("LICENSE"))?;
    result.push_str("\nAdapted GPUI text input: Apache-2.0, Zed Industries and contributors.\n");
    for package in packages {
        let manifest = package["manifest_path"]
            .as_str()
            .ok_or("Missing manifest")?;
        let folder = std::path::Path::new(manifest)
            .parent()
            .ok_or("Missing folder")?;
        result.push_str(&format!(
            "\n=== {} {} | {} ===\n",
            package["name"], package["version"], package["license"]
        ));
        let mut files: Vec<_> = fs::read_dir(folder)?.take(1024).collect::<Result<_, _>>()?;
        files.sort_by_key(|file| file.file_name());
        let mut count = 0;
        for file in files {
            let name = file.file_name().to_string_lossy().to_uppercase();
            if !["LICENSE", "COPYING", "NOTICE"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
                || !file.file_type()?.is_file()
            {
                continue;
            }
            count += 1;
            if count > 16 || file.metadata()?.len() > 4 * 1024 * 1024 {
                return Err("Dependency notice limit exceeded".into());
            }
            result.push_str(&fs::read_to_string(file.path())?);
            result.push('\n');
        }
        if result.len() > 16 * 1024 * 1024 {
            return Err("Notice bundle too large".into());
        }
    }
    for asset in [
        "assets/fonts/OFL.txt",
        "assets/MAP_ICONS_LICENSE.txt",
        "assets/icons/LICENSE.md",
        "NOTICE-LUCIDE",
    ] {
        let text = fs::read_to_string(root.join("crates/noryx-ui").join(asset))?;
        if text.len() > 64 * 1024 {
            return Err("Asset attribution exceeds limit".into());
        }
        result.push_str(&format!("\n=== {asset} ===\n{text}\n"));
    }
    if result.len() > 16 * 1024 * 1024 {
        return Err("Notice bundle too large".into());
    }
    if fs::read(&args[2]).ok().as_deref() != Some(result.as_bytes()) {
        fs::write(&args[2], result)?;
    }
    Ok(())
}
