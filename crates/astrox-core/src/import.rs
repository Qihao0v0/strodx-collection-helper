use crate::error::CoreError;
use crate::fs::DataDir;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Options for importing a level.
pub struct ImportOptions {
    /// Skip pv.mp4 files (default: true). Set to false to include them.
    pub strip_pv: bool,
    /// Auto-tag the imported level into these collections.
    pub auto_tags: Vec<String>,
    /// Overwrite existing level folder (default: false).
    pub overwrite: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            strip_pv: true,
            auto_tags: Vec::new(),
            overwrite: false,
        }
    }
}

/// Result of an import operation.
pub struct ImportResult {
    pub level_id: String,
    pub files_copied: Vec<String>,
    pub files_skipped: Vec<String>,
}

/// Import a level from an input folder, .zip, or .adx into the data directory's levels/.
/// The source must contain at minimum a maidata.txt file.
///
/// Files copied: maidata.txt, bg.* (jpg/png), track.mp3, and any unknown files.
/// Files skipped (if strip_pv=true): pv.mp4.
pub fn import_level(
    data_dir: &DataDir,
    input_path: &Path,
    options: &ImportOptions,
) -> Result<ImportResult, CoreError> {
    if !input_path.exists() {
        return Err(CoreError::NotFound(format!(
            "Input path not found: {}",
            input_path.display()
        )));
    }
    if input_path.is_dir() {
        return import_level_dir(data_dir, input_path, options, None);
    }

    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ext == "zip" || ext == "adx" {
        return import_level_archive(data_dir, input_path, options);
    }

    Err(CoreError::InvalidName(
        "Input path must be a directory, .zip, or .adx file".into(),
    ))
}

fn import_level_dir(
    data_dir: &DataDir,
    input_path: &Path,
    options: &ImportOptions,
    forced_level_id: Option<String>,
) -> Result<ImportResult, CoreError> {
    // Validate minimum requirements: maidata.txt must exist
    let maidata_src = input_path.join("maidata.txt");
    if !maidata_src.exists() {
        return Err(CoreError::NotFound(format!(
            "maidata.txt not found in: {}",
            input_path.display()
        )));
    }

    // Determine level_id from folder name
    let level_id = match forced_level_id {
        Some(id) => id,
        None => input_path
            .file_name()
            .ok_or_else(|| CoreError::InvalidName("Input path has no folder name".into()))?
            .to_string_lossy()
            .to_string(),
    };

    // Check if target already exists
    let target_dir = data_dir.level_path(&level_id);
    if target_dir.exists() && !options.overwrite {
        return Err(CoreError::AlreadyExists(format!(
            "Level '{}' already exists. Use overwrite=true to replace.",
            level_id
        )));
    }

    // Create target directory
    if target_dir.exists() {
        std::fs::remove_dir_all(&target_dir)?;
    }
    std::fs::create_dir_all(&target_dir)?;

    let mut files_copied = Vec::new();
    let mut files_skipped = Vec::new();

    // Copy files from input to target
    for entry in std::fs::read_dir(input_path)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }

        let file_name = entry.file_name();
        let file_name_str = file_name.to_string_lossy();

        // Skip pv.mp4 if strip_pv is enabled
        if file_name_str == "pv.mp4" && options.strip_pv {
            files_skipped.push(file_name_str.to_string());
            continue;
        }

        let dest = target_dir.join(&*file_name);
        std::fs::copy(entry.path(), &dest)?;
        files_copied.push(file_name_str.to_string());
    }

    // Auto-tag if requested
    for tag_name in &options.auto_tags {
        let mgr = crate::collection::CollectionManager::new(data_dir);
        // Try to create the tag first (ignore if already exists)
        match mgr.create(tag_name) {
            Ok(_) | Err(CoreError::AlreadyExists(_)) => {
                mgr.tag(&level_id, tag_name)?;
            }
            Err(e) => return Err(e),
        }
    }

    Ok(ImportResult {
        level_id,
        files_copied,
        files_skipped,
    })
}

fn import_level_archive(
    data_dir: &DataDir,
    input_path: &Path,
    options: &ImportOptions,
) -> Result<ImportResult, CoreError> {
    let level_id = input_path
        .file_stem()
        .ok_or_else(|| CoreError::InvalidName("Input file has no file name".into()))?
        .to_string_lossy()
        .to_string();
    let temp_dir = tempfile::tempdir()?;
    let extracted_dir = temp_dir.path().join(&level_id);
    std::fs::create_dir_all(&extracted_dir)?;
    extract_level_archive(input_path, &extracted_dir)?;
    import_level_dir(data_dir, &extracted_dir, options, Some(level_id))
}

fn extract_level_archive(archive_path: &Path, target_dir: &Path) -> Result<(), CoreError> {
    let file = std::fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| CoreError::InvalidName(format!("Invalid archive: {}", e)))?;
    let root = find_archive_root(&mut archive)?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| CoreError::InvalidName(format!("Invalid archive entry: {}", e)))?;
        if entry.is_dir() {
            continue;
        }
        let Some(relative_name) = archive_relative_file_name(entry.name(), root.as_deref()) else {
            continue;
        };
        let dest = target_dir.join(relative_name);
        let mut out = std::fs::File::create(dest)?;
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf)?;
        out.write_all(&buf)?;
    }

    if !target_dir.join("maidata.txt").exists() {
        return Err(CoreError::NotFound(format!(
            "maidata.txt not found in archive: {}",
            archive_path.display()
        )));
    }

    Ok(())
}

fn find_archive_root<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Result<Option<String>, CoreError> {
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| CoreError::InvalidName(format!("Invalid archive entry: {}", e)))?;
        if entry.is_dir() {
            continue;
        }
        let normalized = entry.name().replace('\\', "/");
        if normalized == "maidata.txt" {
            return Ok(None);
        }
        if let Some(prefix) = normalized.strip_suffix("/maidata.txt") {
            return Ok(Some(prefix.to_string()));
        }
    }
    Err(CoreError::NotFound(
        "maidata.txt not found in archive".into(),
    ))
}

fn archive_relative_file_name(name: &str, root: Option<&str>) -> Option<String> {
    let normalized = name.replace('\\', "/");
    let relative = match root {
        Some(root) => normalized.strip_prefix(&format!("{}/", root))?,
        None => normalized.as_str(),
    };
    if relative.contains('/') || relative.contains('\\') {
        return None;
    }
    let path = PathBuf::from(relative);
    path.file_name().map(|n| n.to_string_lossy().to_string())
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

    fn create_input(dir: &tempfile::TempDir, name: &str, with_pv: bool) -> std::path::PathBuf {
        let input = dir.path().join("input").join(name);
        fs::create_dir_all(&input).unwrap();
        fs::write(
            input.join("maidata.txt"),
            "&title=Test\n&artist=Test\n&wholebpm=140\n",
        )
        .unwrap();
        fs::write(input.join("bg.jpg"), b"fake-jpg").unwrap();
        fs::write(input.join("track.mp3"), b"fake-mp3").unwrap();
        if with_pv {
            fs::write(input.join("pv.mp4"), b"fake-mp4").unwrap();
        }
        input
    }

    #[test]
    fn test_basic_import() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "MySong", false);

        let result = import_level(&data_dir, &input, &ImportOptions::default()).unwrap();
        assert_eq!(result.level_id, "MySong");
        assert_eq!(result.files_copied.len(), 3);
        assert!(result.files_skipped.is_empty());

        // Verify files exist in target
        let target = data_dir.level_path("MySong");
        assert!(target.join("maidata.txt").exists());
        assert!(target.join("bg.jpg").exists());
        assert!(target.join("track.mp3").exists());
    }

    #[test]
    fn test_import_strips_pv() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "WithPV", true);

        let options = ImportOptions {
            strip_pv: true,
            auto_tags: Vec::new(),
            ..Default::default()
        };
        let result = import_level(&data_dir, &input, &options).unwrap();

        assert!(result.files_skipped.contains(&"pv.mp4".to_string()));
        assert!(!data_dir.level_path("WithPV").join("pv.mp4").exists());
    }

    #[test]
    fn test_import_includes_pv() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "WithPV", true);

        let options = ImportOptions {
            strip_pv: false,
            auto_tags: Vec::new(),
            ..Default::default()
        };
        let result = import_level(&data_dir, &input, &options).unwrap();

        assert!(!result.files_skipped.contains(&"pv.mp4".to_string()));
        assert!(data_dir.level_path("WithPV").join("pv.mp4").exists());
    }

    #[test]
    fn test_no_overwrite() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "Existing", false);

        // First import succeeds
        import_level(&data_dir, &input, &ImportOptions::default()).unwrap();

        // Second import with overwrite=false should fail
        let result = import_level(&data_dir, &input, &ImportOptions::default());
        assert!(result.is_err());
        match result {
            Err(CoreError::AlreadyExists(_)) => {}
            _ => panic!("Expected AlreadyExists"),
        }
    }

    #[test]
    fn test_overwrite_allowed() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "Overwritten", false);

        // First import
        import_level(&data_dir, &input, &ImportOptions::default()).unwrap();

        // Second import with overwrite=true
        let options = ImportOptions {
            overwrite: true,
            auto_tags: Vec::new(),
            ..Default::default()
        };
        let result = import_level(&data_dir, &input, &options).unwrap();
        assert_eq!(result.level_id, "Overwritten");
    }

    #[test]
    fn test_missing_maidata() {
        let (dir, data_dir) = setup();
        let input = dir.path().join("input").join("BadInput");
        fs::create_dir_all(&input).unwrap();
        fs::write(input.join("bg.jpg"), b"x").unwrap();

        let result = import_level(&data_dir, &input, &ImportOptions::default());
        assert!(result.is_err());
    }

    #[test]
    fn test_auto_tag() {
        let (dir, data_dir) = setup();
        let input = create_input(&dir, "Tagged", false);

        let options = ImportOptions {
            auto_tags: vec!["AutoTags".into()],
            ..Default::default()
        };
        let result = import_level(&data_dir, &input, &options).unwrap();
        assert_eq!(result.level_id, "Tagged");

        // Verify tagged
        let mgr = crate::collection::CollectionManager::new(&data_dir);
        let songs = mgr.get_songs("AutoTags").unwrap();
        assert!(songs.contains(&"Tagged".to_string()));
    }

    #[test]
    fn test_import_unknown_file() {
        let (dir, data_dir) = setup();
        let input = dir.path().join("input").join("ExtraSong");
        fs::create_dir_all(&input).unwrap();
        fs::write(
            input.join("maidata.txt"),
            "&title=Extra\n&artist=X\n&wholebpm=100\n",
        )
        .unwrap();
        fs::write(input.join("track.mp3"), b"mp3").unwrap();
        fs::write(input.join("SDBK-.wav"), b"wav").unwrap(); // Unknown file

        let result = import_level(&data_dir, &input, &ImportOptions::default()).unwrap();
        assert!(result.files_copied.contains(&"SDBK-.wav".to_string()));
        assert!(data_dir.level_path("ExtraSong").join("SDBK-.wav").exists());
    }

    #[test]
    fn test_bg_png_accepted() {
        let (dir, data_dir) = setup();
        let input = dir.path().join("input").join("PngBg");
        fs::create_dir_all(&input).unwrap();
        fs::write(
            input.join("maidata.txt"),
            "&title=PngBg\n&artist=Y\n&wholebpm=120\n",
        )
        .unwrap();
        fs::write(input.join("bg.png"), b"png").unwrap();
        fs::write(input.join("track.mp3"), b"mp3").unwrap();

        let result = import_level(&data_dir, &input, &ImportOptions::default()).unwrap();
        assert!(result.files_copied.contains(&"bg.png".to_string()));
    }
}
