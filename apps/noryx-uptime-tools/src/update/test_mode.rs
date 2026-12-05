//! Explicit offline updater exercise, restricted to an owned temporary app copy.
use super::*;

fn root() -> Result<Option<PathBuf>> {
    let Some(value) = std::env::var_os("NORYX_UPDATE_TEST_ROOT") else {
        return Ok(None);
    };
    let path = PathBuf::from(value).canonicalize()?;
    crate::save::regular_path(&path)?;
    validate_profile(
        &path,
        &std::env::current_exe()?.canonicalize()?,
        &std::env::temp_dir().canonicalize()?,
    )?;
    Ok(Some(path))
}
fn validate_profile(path: &Path, executable: &Path, temporary: &Path) -> Result<()> {
    ensure!(path.parent() == Some(temporary), "Invalid update test root");
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .context("Test root name missing")?;
    uuid::Uuid::parse_str(
        name.strip_prefix("noryx-update-test-")
            .context("Not an owned test profile")?,
    )?;
    ensure!(
        executable.parent() == Some(path.join("current").as_path()),
        "Local updates require the isolated app copy"
    );
    ensure!(
        path.join("test.json").is_file(),
        "Local update manifest missing"
    );
    Ok(())
}
fn completed(path: &Path) -> Result<bool> {
    let marker = path.join("installed.json");
    if !marker.exists() {
        return Ok(false);
    }
    let data: Value = serde_json::from_slice(&crate::save::bounded_read(&marker, 65536)?)?;
    ensure!(
        data["exe_sha256"].as_str() == Some(hash_file(&path.join("current").join(ASSET))?.as_str()),
        "Local installation marker does not match the app"
    );
    Ok(true)
}
pub fn active() -> bool {
    std::env::var_os("NORYX_UPDATE_TEST_ROOT").is_some()
}
pub fn offer() -> Result<Option<Release>> {
    let path = root()?.context("Not in a local test")?;
    offer_from(&path)
}
fn offer_from(path: &Path) -> Result<Option<Release>> {
    if completed(path)? {
        return Ok(None);
    }
    let payload = path.join(ASSET);
    let data: Value =
        serde_json::from_slice(&crate::save::bounded_read(&path.join("test.json"), 65536)?)?;
    ensure!(
        data["digest"].as_str() == Some(hash_file(&payload)?.as_str()),
        "Local test package changed"
    );
    Ok(Some(Release {
        version: env!("CARGO_PKG_VERSION").into(),
        url: String::new(),
        digest: hash_file(&payload)?,
        size: fs::metadata(&payload)?.len(),
        notes: "# Local updater exercise

## Changes

- Replace only **this temporary app copy**.
- Verify the local package with `SHA-256` and preserve a recovery copy.
- Restart this test window.

Your normal app and saves stay unchanged. No GitHub release or public version change is involved."
            .into(),
        local_file: Some(payload),
    }))
}
pub fn validate(path: &Path) -> Result<()> {
    let root = root()?.context("Local package outside test mode")?;
    ensure!(
        path == root.join(ASSET) && !root.join("installed.json").exists(),
        "Unexpected local update source"
    );
    Ok(())
}
pub fn installed(digest: &str) -> Result<()> {
    if let Some(root) = root()? {
        let data = serde_json::json!({"exe_sha256":digest,"installer_pid":std::process::id()});
        fs::write(
            root.join("installed.json"),
            serde_json::to_vec_pretty(&data)?,
        )?;
    }
    Ok(())
}
pub fn ui_ready() -> Result<()> {
    if let Some(root) = root()?
        && completed(&root)?
    {
        let data = serde_json::json!({"ui_ready":true,"pid":std::process::id(),
            "exe_sha256":hash_file(&std::env::current_exe()?)?});
        fs::write(
            root.join("restarted.json"),
            serde_json::to_vec_pretty(&data)?,
        )?;
    }
    Ok(())
}
pub fn launch(payload: Option<&Path>) -> Result<PathBuf> {
    ensure!(!active(), "Already in an isolated update test");
    let current = std::env::current_exe()?.canonicalize()?;
    let source = payload.unwrap_or(&current);
    verify_executable(source)?;
    let root = std::env::temp_dir().join(format!("noryx-update-test-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("current"))?;
    let target = root.join("current").join(ASSET);
    copy_new(&current, &target, &hash_file(&current)?)?;
    let staged = root.join(ASSET);
    copy_new(source, &staged, &hash_file(source)?)?;
    // Different private bytes exercise real replacement without changing any release/version.
    let mut file = fs::OpenOptions::new().append(true).open(&staged)?;
    file.write_all(b"NORYX LOCAL UPDATE TEST\n")?;
    file.sync_all()?;
    fs::write(
        root.join("test.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
        "version":env!("CARGO_PKG_VERSION"),"digest":hash_file(&staged)?,"source_sha256":hash_file(&current)?}))?,
    )?;
    let mut command = Command::new(&target);
    command
        .env("NORYX_UPDATE_TEST_ROOT", &root)
        .env("APPDATA", root.join("profile/appdata"))
        .env("LOCALAPPDATA", root.join("profile/local"))
        .env("XDG_DATA_HOME", root.join("profile/appdata"))
        .env("XDG_CACHE_HOME", root.join("profile/local"))
        .current_dir(&root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut command);
    command
        .spawn()
        .context("Cannot open isolated updater test")?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_profiles_refuse_other_executables_and_non_owned_roots() {
        let temporary = std::env::temp_dir().canonicalize().unwrap();
        let root = temporary.join(format!("noryx-update-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("test.json"), b"{}").unwrap();
        let executable = root.join("current").join(ASSET);
        assert!(validate_profile(&root, &executable, &temporary).is_ok());
        assert!(validate_profile(&root, &temporary.join(ASSET), &temporary).is_err());
        assert!(validate_profile(&root, &executable, &root).is_err());
        fs::remove_file(root.join("test.json")).unwrap();
        assert!(validate_profile(&root, &executable, &temporary).is_err());
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn tampered_fixtures_and_false_completion_markers_are_rejected() {
        let root =
            std::env::temp_dir().join(format!("noryx-update-fixture-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        fs::create_dir(root.join("current")).unwrap();
        let payload = root.join(ASSET);
        fs::write(&payload, b"expected package").unwrap();
        fs::write(
            root.join("test.json"),
            serde_json::to_vec(&serde_json::json!({"digest":hash_file(&payload).unwrap()}))
                .unwrap(),
        )
        .unwrap();
        assert!(offer_from(&root).unwrap().is_some());
        fs::write(&payload, b"changed package").unwrap();
        assert!(offer_from(&root).is_err());
        fs::write(root.join("current").join(ASSET), b"restored previous app").unwrap();
        fs::write(
            root.join("installed.json"),
            br#"{"exe_sha256":"sha256:wrong"}"#,
        )
        .unwrap();
        assert!(completed(&root).is_err());
        for path in [
            root.join("current").join(ASSET),
            payload,
            root.join("test.json"),
            root.join("installed.json"),
        ] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(root.join("current")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
