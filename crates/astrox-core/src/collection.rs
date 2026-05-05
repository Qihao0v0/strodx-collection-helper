use crate::error::CoreError;
use crate::fs::DataDir;
use crate::manifest;
use crate::types::{Collection, CollectionSummary};
use std::fs;

pub struct CollectionManager<'a> {
    data_dir: &'a DataDir,
}

impl<'a> CollectionManager<'a> {
    pub fn new(data_dir: &'a DataDir) -> Self {
        Self { data_dir }
    }

    fn sanitize_name(name: &str) -> String {
        name.chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                _ => c,
            })
            .collect()
    }

    pub fn list_all(&self) -> Result<Vec<CollectionSummary>, CoreError> {
        let names = self.data_dir.list_collections()?;
        let mut summaries = Vec::new();
        for name in &names {
            let path = self.data_dir.collection_manifest_path(name);
            if path.exists() {
                let coll = manifest::read_manifest(&path)?;
                summaries.push(CollectionSummary {
                    name: coll.name,
                    song_count: coll.level_ids.len(),
                });
            }
        }
        summaries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(summaries)
    }

    pub fn read(&self, name: &str) -> Result<Collection, CoreError> {
        let path = self.data_dir.collection_manifest_path(name);
        if !path.exists() {
            return Err(CoreError::NotFound(format!(
                "Collection not found: {}",
                name
            )));
        }
        manifest::read_manifest(&path)
    }

    pub fn create(&self, name: &str) -> Result<Collection, CoreError> {
        let sanitized = Self::sanitize_name(name);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidName(
                "Collection name cannot be empty".into(),
            ));
        }
        let coll_dir = self.data_dir.collections_dir().join(&sanitized);
        if coll_dir.exists() {
            return Err(CoreError::AlreadyExists(format!(
                "Collection already exists: {}",
                sanitized
            )));
        }
        let collection = Collection {
            name: name.to_string(),
            id: None,
            server_url: None,
            level_ids: Vec::new(),
        };
        let manifest_path = coll_dir.join("manifest.json");
        let lock_path = coll_dir.with_extension("lock");
        let _lock = fs::File::create(&lock_path)?;
        fs2::FileExt::lock_exclusive(&_lock)?;
        manifest::write_manifest(&manifest_path, &collection)?;
        fs2::FileExt::unlock(&_lock)?;
        drop(_lock);
        let _ = fs::remove_file(&lock_path);
        Ok(collection)
    }

    pub fn delete(&self, name: &str) -> Result<(), CoreError> {
        let coll_dir = self.data_dir.collections_dir().join(name);
        if !coll_dir.exists() {
            return Err(CoreError::NotFound(format!(
                "Collection not found: {}",
                name
            )));
        }
        let lock_path = coll_dir.with_extension("lock");
        let _lock = fs::File::create(&lock_path)?;
        fs2::FileExt::lock_exclusive(&_lock)?;
        fs::remove_dir_all(&coll_dir)?;
        fs2::FileExt::unlock(&_lock)?;
        drop(_lock);
        let _ = fs::remove_file(&lock_path);
        Ok(())
    }

    pub fn rename(&self, old_name: &str, new_name: &str) -> Result<(), CoreError> {
        let sanitized = Self::sanitize_name(new_name);
        if sanitized.is_empty() {
            return Err(CoreError::InvalidName("New name cannot be empty".into()));
        }
        let old_dir = self.data_dir.collections_dir().join(old_name);
        if !old_dir.exists() {
            return Err(CoreError::NotFound(format!(
                "Collection not found: {}",
                old_name
            )));
        }
        let new_dir = self.data_dir.collections_dir().join(&sanitized);
        if new_dir.exists() {
            return Err(CoreError::AlreadyExists(format!(
                "Target already exists: {}",
                sanitized
            )));
        }
        let manifest_path = old_dir.join("manifest.json");
        let mut collection = manifest::read_manifest(&manifest_path)?;
        collection.name = new_name.to_string();
        fs::create_dir(&new_dir)?;
        manifest::write_manifest(&new_dir.join("manifest.json"), &collection)?;
        fs::remove_dir_all(&old_dir)?;
        Ok(())
    }

    pub fn tag(&self, level_id: &str, collection_name: &str) -> Result<(), CoreError> {
        let manifest_path = self.data_dir.collection_manifest_path(collection_name);
        if !manifest_path.exists() {
            return Err(CoreError::NotFound(format!(
                "Collection not found: {}",
                collection_name
            )));
        }
        let mut collection = manifest::read_manifest(&manifest_path)?;
        if !collection.level_ids.contains(&level_id.to_string()) {
            collection.level_ids.push(level_id.to_string());
            manifest::write_manifest(&manifest_path, &collection)?;
        }
        Ok(())
    }

    pub fn untag(&self, level_id: &str, collection_name: &str) -> Result<(), CoreError> {
        let manifest_path = self.data_dir.collection_manifest_path(collection_name);
        if !manifest_path.exists() {
            return Err(CoreError::NotFound(format!(
                "Collection not found: {}",
                collection_name
            )));
        }
        let mut collection = manifest::read_manifest(&manifest_path)?;
        collection.level_ids.retain(|id| id != level_id);
        manifest::write_manifest(&manifest_path, &collection)?;
        Ok(())
    }

    pub fn get_songs(&self, collection_name: &str) -> Result<Vec<String>, CoreError> {
        let collection = self.read(collection_name)?;
        Ok(collection.level_ids)
    }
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
    fn test_create_and_read() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        let coll = mgr.create("Test").unwrap();
        assert_eq!(coll.name, "Test");
        assert!(coll.level_ids.is_empty());
        let read = mgr.read("Test").unwrap();
        assert_eq!(read.name, "Test");
    }

    #[test]
    fn test_create_duplicate() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        mgr.create("Test").unwrap();
        assert!(mgr.create("Test").is_err());
    }

    #[test]
    fn test_tag_and_untag() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        mgr.create("Favorites").unwrap();
        mgr.tag("song1", "Favorites").unwrap();
        mgr.tag("song2", "Favorites").unwrap();
        mgr.tag("song1", "Favorites").unwrap(); // dedup
        let songs = mgr.get_songs("Favorites").unwrap();
        assert_eq!(songs.len(), 2);
        mgr.untag("song1", "Favorites").unwrap();
        let songs = mgr.get_songs("Favorites").unwrap();
        assert_eq!(songs.len(), 1);
    }

    #[test]
    fn test_rename() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        mgr.create("Old").unwrap();
        mgr.tag("x", "Old").unwrap();
        mgr.rename("Old", "New").unwrap();
        assert!(mgr.read("Old").is_err());
        let renamed = mgr.read("New").unwrap();
        assert_eq!(renamed.name, "New");
    }

    #[test]
    fn test_delete() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        mgr.create("Temp").unwrap();
        mgr.delete("Temp").unwrap();
        assert!(mgr.read("Temp").is_err());
    }

    #[test]
    fn test_list_all() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        mgr.create("B").unwrap();
        mgr.create("A").unwrap();
        mgr.tag("s1", "A").unwrap();
        mgr.tag("s2", "A").unwrap();
        let list = mgr.list_all().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "A");
        assert_eq!(list[0].song_count, 2);
    }

    #[test]
    fn test_sanitize_name() {
        assert_eq!(CollectionManager::sanitize_name("bad/name"), "bad_name");
        assert_eq!(CollectionManager::sanitize_name("a:b*c"), "a_b_c");
        assert_eq!(CollectionManager::sanitize_name("valid"), "valid");
    }

    #[test]
    fn test_tag_nonexistent_collection() {
        let (_dir, data_dir) = setup();
        let mgr = CollectionManager::new(&data_dir);
        assert!(mgr.tag("song", "NoExist").is_err());
    }
}
