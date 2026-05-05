use crate::error::CoreError;
use crate::fs::DataDir;
use crate::types::{CleanupReport, PvFile};

pub fn scan_pv(data_dir: &DataDir) -> Result<Vec<PvFile>, CoreError> {
    let levels_dir = data_dir.levels_dir();
    let mut files = Vec::new();
    if !levels_dir.exists() {
        return Ok(files);
    }
    for entry in std::fs::read_dir(&levels_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let level_name = entry.file_name().to_string_lossy().to_string();
            let pv_path = entry.path().join("pv.mp4");
            if pv_path.exists() && pv_path.is_file() {
                let metadata = std::fs::metadata(&pv_path)?;
                files.push(PvFile {
                    level_id: level_name,
                    path: pv_path.to_string_lossy().to_string(),
                    size: metadata.len(),
                });
            }
        }
    }
    Ok(files)
}

pub fn delete_all_pv(data_dir: &DataDir) -> Result<CleanupReport, CoreError> {
    let files = scan_pv(data_dir)?;
    let mut deleted = 0;
    let mut bytes_freed: u64 = 0;
    for file in &files {
        match std::fs::remove_file(&file.path) {
            Ok(()) => {
                deleted += 1;
                bytes_freed += file.size;
            }
            Err(e) => eprintln!("Warning: Failed to delete {}: {}", file.path, e),
        }
    }
    Ok(CleanupReport {
        files_deleted: deleted,
        bytes_freed,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use std::fs;

    fn setup() -> (tempfile::TempDir, DataDir) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();
        let data_dir = DataDir::new(dir.path()).unwrap();
        (dir, data_dir)
    }

    #[test]
    fn test_scan_empty() {
        let (_dir, data_dir) = setup();
        assert!(scan_pv(&data_dir).unwrap().is_empty());
    }

    #[test]
    fn test_scan_with_pv() {
        let (dir, data_dir) = setup();
        let level_dir = dir.path().join("levels").join("SongA");
        fs::create_dir(&level_dir).unwrap();
        fs::write(level_dir.join("pv.mp4"), b"fake video").unwrap();
        let files = scan_pv(&data_dir).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].level_id, "SongA");
    }

    #[test]
    fn test_delete_all_pv() {
        let (dir, data_dir) = setup();
        let level_dir = dir.path().join("levels").join("SongA");
        fs::create_dir(&level_dir).unwrap();
        fs::write(level_dir.join("pv.mp4"), b"aaaa").unwrap();
        let report = delete_all_pv(&data_dir).unwrap();
        assert_eq!(report.files_deleted, 1);
        assert!(scan_pv(&data_dir).unwrap().is_empty());
    }

    #[test]
    fn test_delete_idempotent() {
        let (_dir, data_dir) = setup();
        let r1 = delete_all_pv(&data_dir).unwrap();
        assert_eq!(r1.files_deleted, 0);
        let r2 = delete_all_pv(&data_dir).unwrap();
        assert_eq!(r2.files_deleted, 0);
    }

    #[test]
    fn test_scan_multiple_pv() {
        let (dir, data_dir) = setup();
        for name in &["A", "B", "C"] {
            let d = dir.path().join("levels").join(name);
            fs::create_dir(&d).unwrap();
            fs::write(d.join("pv.mp4"), b"x").unwrap();
        }
        assert_eq!(scan_pv(&data_dir).unwrap().len(), 3);
    }

    #[test]
    fn test_real_mai_data_no_pv() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");
        let data_dir = DataDir::new(&mai_path).unwrap();
        assert!(scan_pv(&data_dir).unwrap().is_empty());
    }
}
