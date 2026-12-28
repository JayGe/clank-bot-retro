use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub fn load<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).with_context(|| format!("{} is damaged", path.display())),
        Err(missing) if missing.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(problem) => Err(problem.into()),
    }
}

pub fn update<T: Serialize + DeserializeOwned + Default, R>(
    path: &Path,
    held: &mut T,
    change: impl FnOnce(&mut T) -> R,
) -> Result<R> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let turn = std::fs::File::create(path.with_extension("lock"))?;
    turn.lock()?;
    *held = load(path)?;
    let changed = change(held);
    write_private(path, &serde_json::to_vec_pretty(held)?)?;
    Ok(changed)
}

pub fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("new");
    let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&fresh)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(std::fs::rename(fresh, path)?)
}

pub fn random_hex(bytes: usize) -> Result<String> {
    let mut random = vec![0u8; bytes];
    getrandom::fill(&mut random).map_err(|problem| anyhow::anyhow!("no random numbers: {problem}"))?;
    Ok(random.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn secret(path: &Path) -> Result<String> {
    if !path.exists() {
        write_private(path, random_hex(32)?.as_bytes())?;
    }
    Ok(std::fs::read_to_string(path)?.trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_secret_is_private_and_stays_the_same() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("data/key.txt");
        let first = secret(&path).unwrap();
        assert!(first.len() >= 40 && first == secret(&path).unwrap());
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    }

    #[test]
    fn a_damaged_file_is_an_error_and_not_forgotten() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("memory.json");
        std::fs::write(&path, "{oops").unwrap();
        assert!(load::<Vec<String>>(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{oops");
    }
}
