use crate::error::CoreError;
use std::path::{Path, PathBuf};

/// Represents a data directory containing `levels/` and `collections/` subdirectories.
/// This is the --data-dir root for both CLI and GUI.
#[derive(Debug, Clone)]
pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    /// Create a new DataDir. Validates that the path exists and contains
    /// `levels/` and `collections/` subdirectories.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, CoreError> {
        let root = path.into();
        if !root.exists() {
            return Err(CoreError::NotFound(format!(
                "Data directory not found: {}",
                root.display()
            )));
        }
        let levels = root.join("levels");
        let collections = root.join("collections");
        if !levels.exists() || !levels.is_dir() {
            return Err(CoreError::NotFound(format!(
                "levels/ directory not found in: {}",
                root.display()
            )));
        }
        if !collections.exists() || !collections.is_dir() {
            return Err(CoreError::NotFound(format!(
                "collections/ directory not found in: {}",
                root.display()
            )));
        }
        Ok(Self { root })
    }

    /// Return the root path.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Return the levels directory path.
    pub fn levels_dir(&self) -> PathBuf {
        self.root.join("levels")
    }

    /// Return the collections directory path.
    pub fn collections_dir(&self) -> PathBuf {
        self.root.join("collections")
    }

    /// List all level folder names (non-recursive, directories only).
    pub fn list_levels(&self) -> Result<Vec<String>, CoreError> {
        let levels = self.levels_dir();
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&levels)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Get the path to a specific level folder.
    pub fn level_path(&self, level_id: &str) -> PathBuf {
        self.levels_dir().join(level_id)
    }

    /// List all collection folder names (directories only).
    pub fn list_collections(&self) -> Result<Vec<String>, CoreError> {
        let collections = self.collections_dir();
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&collections)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Get the path to a collection's manifest.json.
    pub fn collection_manifest_path(&self, name: &str) -> PathBuf {
        self.collections_dir().join(name).join("manifest.json")
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;

    #[test]
    fn test_new_with_valid_dir() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();

        let data_dir = DataDir::new(dir.path()).unwrap();
        assert_eq!(data_dir.levels_dir(), dir.path().join("levels"));
        assert_eq!(data_dir.collections_dir(), dir.path().join("collections"));
    }

    #[test]
    fn test_new_without_levels() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();

        let result = DataDir::new(dir.path());
        assert!(result.is_err());
        match result {
            Err(CoreError::NotFound(msg)) => assert!(msg.contains("levels")),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_new_without_collections() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();

        let result = DataDir::new(dir.path());
        assert!(result.is_err());
        match result {
            Err(CoreError::NotFound(msg)) => assert!(msg.contains("collections")),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[test]
    fn test_list_levels() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();
        fs::create_dir(dir.path().join("levels").join("SongA")).unwrap();
        fs::create_dir(dir.path().join("levels").join("SongB")).unwrap();
        // Create a file in levels/ — should NOT be listed
        fs::write(dir.path().join("levels").join("not_a_dir.txt"), "hello").unwrap();

        let data_dir = DataDir::new(dir.path()).unwrap();
        let levels = data_dir.list_levels().unwrap();
        assert_eq!(levels.len(), 2);
        assert!(levels.contains(&"SongA".to_string()));
        assert!(levels.contains(&"SongB".to_string()));
        assert!(!levels.contains(&"not_a_dir.txt".to_string()));
    }

    #[test]
    fn test_list_collections() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();
        fs::create_dir(dir.path().join("collections").join("Favorites")).unwrap();
        fs::create_dir(dir.path().join("collections").join("最近在推")).unwrap();

        let data_dir = DataDir::new(dir.path()).unwrap();
        let collections = data_dir.list_collections().unwrap();
        assert_eq!(collections.len(), 2);
        assert!(collections.contains(&"Favorites".to_string()));
        assert!(collections.contains(&"最近在推".to_string()));
    }

    #[test]
    fn test_level_path_and_manifest_path() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();

        let data_dir = DataDir::new(dir.path()).unwrap();
        assert_eq!(
            data_dir.level_path("Future"),
            dir.path().join("levels").join("Future")
        );
        assert_eq!(
            data_dir.collection_manifest_path("TestTag"),
            dir.path()
                .join("collections")
                .join("TestTag")
                .join("manifest.json")
        );
    }

    #[test]
    fn test_real_mai_data() {
        // Test with the real mai/ data directory
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");

        let data_dir = DataDir::new(&mai_path).unwrap();
        let levels = data_dir.list_levels().unwrap();
        // Should have 79 levels (or close to it)
        assert!(levels.len() >= 70);
        assert!(levels.contains(&"Future".to_string()));

        let collections = data_dir.list_collections().unwrap();
        assert!(collections.len() >= 2);
        assert!(collections.contains(&"01. maimai".to_string()));
    }
}
