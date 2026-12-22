//! The one-time copy of the SketchCraft preferences (specification 018, FR-010, research R3).
use std::io::{ErrorKind, Write};
use std::path::Path;

/// The file name that `eframe` uses in its storage folder.
const FILE: &str = "app.ron";

/// Copies the preferences from `old_dir` to `new_dir`, if `new_dir` has none. The old file stays.
/// If the copy fails, the new file stays missing.
// shortcut: two first starts at the same moment copy the same file two times, lock if that matters.
pub fn take_old(old_dir: &Path, new_dir: &Path) -> std::io::Result<()> {
    let new = new_dir.join(FILE);
    if new.try_exists()? {
        return Ok(());
    }
    let content = match std::fs::read(old_dir.join(FILE)) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    std::fs::create_dir_all(new_dir)?;
    let temporary = new_dir.join(format!("{FILE}.{}.tmp", std::process::id()));
    let write = || -> std::io::Result<()> {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&content)?;
        file.sync_all()?;
        std::fs::rename(&temporary, &new)
    };
    write().inspect_err(|_| {
        // The temporary file can be missing; that is not a second error.
        let _ = std::fs::remove_file(&temporary);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// An empty temporary folder with the paths of the old and the new storage folder.
    fn folders(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "sketchanova-preferences-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let (old, new) = (root.join("SketchCraft"), root.join("SketchaNova"));
        std::fs::create_dir_all(&old).unwrap();
        (root, old, new)
    }

    fn files(dir: &Path) -> Vec<std::ffi::OsString> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect()
    }

    #[test]
    fn the_old_file_is_copied_and_stays() {
        let (root, old, new) = folders("copy");
        std::fs::write(old.join(FILE), "{\"pins\":\"old\"}").unwrap();
        take_old(&old, &new).unwrap();
        for dir in [&old, &new] {
            assert_eq!(
                std::fs::read(dir.join(FILE)).unwrap(),
                b"{\"pins\":\"old\"}"
            );
            assert_eq!(files(dir), [FILE], "no partial file");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_existing_new_file_stays() {
        let (root, old, new) = folders("exists");
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join(FILE), "new").unwrap();
        // Without an old file, and with the two files.
        take_old(&old, &new).unwrap();
        std::fs::write(old.join(FILE), "old").unwrap();
        take_old(&old, &new).unwrap();
        assert_eq!(std::fs::read(new.join(FILE)).unwrap(), b"new");
        assert_eq!(std::fs::read(old.join(FILE)).unwrap(), b"old");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn no_old_file_makes_nothing() {
        let (root, old, new) = folders("none");
        take_old(&old, &new).unwrap();
        take_old(&root.join("missing"), &new).unwrap();
        assert!(!new.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_failed_copy_leaves_no_file_and_a_later_start_succeeds() {
        let (root, old, new) = folders("failed");
        std::fs::write(old.join(FILE), "old").unwrap();
        // A folder in place of the temporary file makes the write fail.
        let block = new.join(format!("{FILE}.{}.tmp", std::process::id()));
        std::fs::create_dir_all(&block).unwrap();
        assert!(take_old(&old, &new).is_err());
        assert!(!new.join(FILE).exists());
        assert_eq!(std::fs::read(old.join(FILE)).unwrap(), b"old");
        std::fs::remove_dir(block).unwrap();
        take_old(&old, &new).unwrap();
        assert_eq!(std::fs::read(new.join(FILE)).unwrap(), b"old");
        assert_eq!(files(&new), [FILE]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn damaged_content_is_copied_without_a_change() {
        let (root, old, new) = folders("damaged");
        let damaged = [0_u8, 159, 146, 150, b'{'];
        std::fs::write(old.join(FILE), damaged).unwrap();
        take_old(&old, &new).unwrap();
        assert_eq!(std::fs::read(new.join(FILE)).unwrap(), damaged);
        assert_eq!(std::fs::read(old.join(FILE)).unwrap(), damaged);
        std::fs::remove_dir_all(root).unwrap();
    }
}
