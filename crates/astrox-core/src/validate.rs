use crate::error::CoreError;
use crate::fs::DataDir;
use crate::index::ChartIndex;
use crate::types::BrokenRef;

/// Check all collection manifests for levelIds that don't exist in levels/.
pub fn validate_references(
    data_dir: &DataDir,
    index: &ChartIndex,
) -> Result<Vec<BrokenRef>, CoreError> {
    let collection_names = data_dir.list_collections()?;
    let mut broken = Vec::new();

    for name in &collection_names {
        let manifest_path = data_dir.collection_manifest_path(name);
        if !manifest_path.exists() {
            continue;
        }
        let collection = crate::manifest::read_manifest(&manifest_path)?;
        for level_id in &collection.level_ids {
            if index.get(level_id).is_none() {
                broken.push(BrokenRef {
                    collection_name: collection.name.clone(),
                    broken_level_id: level_id.clone(),
                });
            }
        }
    }

    Ok(broken)
}

/// Remove all broken references from a collection's manifest.
/// Returns the number of references removed.
pub fn fix_broken_refs(data_dir: &DataDir, collection_name: &str) -> Result<usize, CoreError> {
    let manifest_path = data_dir.collection_manifest_path(collection_name);
    if !manifest_path.exists() {
        return Err(CoreError::NotFound(format!(
            "Collection not found: {}",
            collection_name
        )));
    }

    let mut collection = crate::manifest::read_manifest(&manifest_path)?;
    let before = collection.level_ids.len();
    collection
        .level_ids
        .retain(|id| data_dir.level_path(id).exists());
    let removed = before - collection.level_ids.len();

    if removed > 0 {
        crate::manifest::write_manifest(&manifest_path, &collection)?;
    }

    Ok(removed)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::game::MaiMai;
    use std::fs;

    fn setup() -> (tempfile::TempDir, DataDir) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();
        // Create a real level
        let level_dir = dir.path().join("levels").join("RealSong");
        fs::create_dir(&level_dir).unwrap();
        fs::write(
            level_dir.join("maidata.txt"),
            "&title=RealSong\n&artist=Test\n&wholebpm=120\n&lv_1=3\n",
        )
        .unwrap();
        let data_dir = DataDir::new(dir.path()).unwrap();
        (dir, data_dir)
    }

    #[test]
    fn test_detect_broken_ref() {
        let (_dir, data_dir) = setup();
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();

        // Create a manifest with a reference to a non-existent level
        let coll_dir = data_dir.collections_dir().join("TestTag");
        fs::create_dir(&coll_dir).unwrap();
        let collection = crate::types::Collection {
            name: "TestTag".into(),
            id: None,
            server_url: None,
            level_ids: vec!["RealSong".into(), "GhostSong".into()],
        };
        crate::manifest::write_manifest(&coll_dir.join("manifest.json"), &collection).unwrap();

        let broken = validate_references(&data_dir, &index).unwrap();
        assert_eq!(broken.len(), 1);
        assert_eq!(broken[0].collection_name, "TestTag");
        assert_eq!(broken[0].broken_level_id, "GhostSong");
    }

    #[test]
    fn test_no_broken_when_all_valid() {
        let (_dir, data_dir) = setup();
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();

        let coll_dir = data_dir.collections_dir().join("CleanTag");
        fs::create_dir(&coll_dir).unwrap();
        let collection = crate::types::Collection {
            name: "CleanTag".into(),
            id: None,
            server_url: None,
            level_ids: vec!["RealSong".into()],
        };
        crate::manifest::write_manifest(&coll_dir.join("manifest.json"), &collection).unwrap();

        let broken = validate_references(&data_dir, &index).unwrap();
        assert!(broken.is_empty());
    }

    #[test]
    fn test_fix_broken_refs() {
        let (_dir, data_dir) = setup();

        let coll_dir = data_dir.collections_dir().join("ToFix");
        fs::create_dir(&coll_dir).unwrap();
        let collection = crate::types::Collection {
            name: "ToFix".into(),
            id: None,
            server_url: None,
            level_ids: vec!["RealSong".into(), "DeadSong".into(), "AlsoDead".into()],
        };
        crate::manifest::write_manifest(&coll_dir.join("manifest.json"), &collection).unwrap();

        let removed = fix_broken_refs(&data_dir, "ToFix").unwrap();
        assert_eq!(removed, 2);

        let fixed = crate::manifest::read_manifest(&coll_dir.join("manifest.json")).unwrap();
        assert_eq!(fixed.level_ids, vec!["RealSong"]);
    }

    #[test]
    fn test_real_mai_data_clean() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");
        let data_dir = DataDir::new(&mai_path).unwrap();
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();

        let broken = validate_references(&data_dir, &index).unwrap();
        assert!(
            broken.is_empty(),
            "Real mai/ data should have 0 broken references. Found: {:?}",
            broken
        );
    }
}
