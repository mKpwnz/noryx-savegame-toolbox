//! Resolve and replace the outer AppImage, never its read-only mounted inner executable.
use super::{Prepared, copy_new, hash_file};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub(super) fn target() -> Result<PathBuf> {
    resolve_target(
        &std::env::current_exe()?.canonicalize()?,
        std::env::var_os("APPDIR").map(PathBuf::from).as_deref(),
        std::env::var_os("APPIMAGE").map(PathBuf::from).as_deref(),
    )
}

fn resolve_target(current: &Path, appdir: Option<&Path>, image: Option<&Path>) -> Result<PathBuf> {
    let (Some(appdir), Some(image)) = (appdir, image) else {
        return Ok(current.to_path_buf());
    };
    // Child tools and the isolated raw-ELF updater fixture can inherit AppImage variables.
    if !appdir.is_absolute() || !current.starts_with(appdir) {
        return Ok(current.to_path_buf());
    }
    let appdir = appdir
        .canonicalize()
        .context("AppImage mount is unavailable")?;
    if current.strip_prefix(&appdir).ok() != Some(Path::new("usr/bin/noryx-uptime-tools")) {
        return Ok(current.to_path_buf());
    }
    crate::save::regular_path(image)?;
    let mut header = [0; 64];
    fs::File::open(image)?.read_exact(&mut header)?;
    ensure!(
        &header[..4] == b"\x7fELF" && &header[8..11] == b"AI\x02",
        "Invalid outer AppImage"
    );
    Ok(image.canonicalize()?)
}

pub(super) fn replace(prepared: &Prepared) -> Result<()> {
    let parent = prepared
        .target
        .parent()
        .context("AppImage directory unavailable")?;
    let temporary = parent.join(format!(".noryx-install-{}", uuid::Uuid::new_v4()));
    let result = (|| {
        copy_new(&prepared.stage, &temporary, &prepared.release.digest)?;
        ensure!(
            hash_file(&prepared.target)? == prepared.previous_hash,
            "App changed during replacement"
        );
        fs::rename(&temporary, &prepared.target)
            .context("Cannot replace app in its current directory")?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::resolve_target;
    use std::{fs, path::Path};
    #[test]
    fn mounted_image_resolves_outer_file_but_inherited_environment_cannot_redirect_a_child() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let appdir = root.join("mount");
        fs::create_dir_all(appdir.join("usr/bin")).unwrap();
        let inner = appdir.join("usr/bin/noryx-uptime-tools");
        fs::write(&inner, b"owned test executable").unwrap();
        let image = root.join("Tools.AppImage");
        let mut bytes = [0; 64];
        bytes[..4].copy_from_slice(b"\x7fELF");
        bytes[8..11].copy_from_slice(b"AI\x02");
        fs::write(&image, bytes).unwrap();
        assert_eq!(
            resolve_target(&inner, Some(&appdir), Some(&image)).unwrap(),
            image
        );
        let child = Path::new("/owned-test-child");
        assert_eq!(
            resolve_target(child, Some(&appdir), Some(&image)).unwrap(),
            child
        );
        fs::write(&image, b"not an AppImage").unwrap();
        assert!(resolve_target(&inner, Some(&appdir), Some(&image)).is_err());
        fs::remove_dir_all(root).unwrap();
        assert_eq!(
            resolve_target(child, Some(&appdir), Some(&image)).unwrap(),
            child
        );
    }

    #[test]
    fn replacement_swaps_the_outer_file_and_refuses_an_external_change() {
        use super::super::{Prepared, Release, hash_file};
        for changed in [false, true] {
            let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
            let folder = root.join("cache");
            fs::create_dir_all(&folder).unwrap();
            let stage = folder.join("new.AppImage");
            let target = root.join("Tools.AppImage");
            fs::write(&stage, b"new owned package").unwrap();
            fs::write(&target, b"previous owned package").unwrap();
            let prepared = Prepared {
                previous_hash: hash_file(&target).unwrap(),
                release: Release {
                    version: "0.1.1".into(),
                    url: String::new(),
                    notes: String::new(),
                    digest: hash_file(&stage).unwrap(),
                    size: 17,
                    local_file: None,
                },
                target: target.clone(),
                stage: stage.clone(),
                folder,
            };
            if changed {
                fs::write(&target, b"external change").unwrap();
            }
            let result = super::replace(&prepared);
            if changed {
                assert!(result.is_err());
                assert_eq!(fs::read(&target).unwrap(), b"external change");
            } else {
                result.unwrap();
                assert_eq!(fs::read(&target).unwrap(), b"new owned package");
                assert_eq!(fs::read(&stage).unwrap(), b"new owned package");
            }
            assert!(!fs::read_dir(&root).unwrap().take(16).any(|entry| {
                entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".noryx-install-")
            }));
            drop(prepared);
            fs::remove_dir_all(root).unwrap();
        }
    }
}
