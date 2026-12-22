//! The one-time copy of the SketchCraft preferences (specification 018, FR-010, research R3).
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The file name that `eframe` uses in its storage folder.
const FILE: &str = "app.ron";

/// The application name before specification 018.
const OLD_APP: &str = "SketchCraft";

/// Copies the old preferences to the folder `new`, if that is necessary. If this fails, the result
/// is a new temporary file for this run. Without it, `eframe` makes the file in `new`, and no later
/// start copies the old preferences.
pub fn prepare(new: Option<PathBuf>) -> Option<PathBuf> {
    prepare_from(&eframe::storage_dir(OLD_APP)?, &new?)
}

fn prepare_from(old: &Path, new: &Path) -> Option<PathBuf> {
    let error = take_old(old, new).err()?;
    eprintln!(
        "SketchaNova cannot use the preferences: {error}. \
         It uses standard settings. The next start tries again."
    );
    let time = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .map_or(0, |t| t.as_nanos());
    // The folder is new for each run, so that no file of an earlier run is in it.
    let folder = format!("sketchanova-{}-{time}", std::process::id());
    Some(std::env::temp_dir().join(folder).join(FILE))
}

/// Copies the preferences from `old_dir` to `new_dir`, if `new_dir` has none. The old file stays.
/// If the copy fails, the new file stays missing. It is an error if the new file is not readable or
/// is a link to the old file, because `eframe` then replaces its content.
// shortcut: two first starts at the same moment copy the same file two times, lock if that matters.
pub fn take_old(old_dir: &Path, new_dir: &Path) -> std::io::Result<()> {
    let new = new_dir.join(FILE);
    let old = old_dir.join(FILE);
    if new.try_exists()? {
        std::fs::File::open(&new)?;
        let real = std::fs::canonicalize(&new)?;
        return if std::fs::canonicalize(&old).is_ok_and(|old| old == real) {
            Err(std::io::Error::other(
                "The new file is a link to the old file",
            ))
        } else {
            Ok(())
        };
    }
    let content = match std::fs::read(&old) {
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
    fn a_failed_copy_gives_a_new_temporary_file_for_this_run() {
        let (root, old, new) = folders("fallback");
        std::fs::write(old.join(FILE), "old").unwrap();
        // A file in place of the new folder makes the copy fail.
        std::fs::write(&new, "").unwrap();
        let first = prepare_from(&old, &new).unwrap();
        let second = prepare_from(&old, &new).unwrap();
        assert_ne!(first, second);
        for path in [first, second] {
            assert!(!path.starts_with(&new) && !path.parent().unwrap().exists());
        }
        std::fs::remove_file(&new).unwrap();
        assert_eq!(prepare_from(&old, &new), None);
        assert_eq!(std::fs::read(new.join(FILE)).unwrap(), b"old");
        assert_eq!(prepare_from(&old, &new), None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_old_file_and_an_unreadable_file_are_not_used() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let (root, old, new) = folders("link");
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join(FILE), "old").unwrap();
        symlink(old.join(FILE), new.join(FILE)).unwrap();
        assert!(prepare_from(&old, &new).is_some());
        std::fs::remove_file(new.join(FILE)).unwrap();

        std::fs::write(new.join(FILE), "new").unwrap();
        let mode = |m| std::fs::set_permissions(new.join(FILE), PermissionsExt::from_mode(m));
        mode(0o200).unwrap();
        // The root user can read each file.
        if std::fs::read(new.join(FILE)).is_err() {
            assert!(prepare_from(&old, &new).is_some());
        }
        mode(0o600).unwrap();
        assert_eq!(prepare_from(&old, &new), None);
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
