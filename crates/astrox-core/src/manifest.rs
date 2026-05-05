use crate::error::CoreError;
use crate::types::Collection;
use std::path::Path;

/// Read a manifest.json file and parse it into a Collection.
pub fn read_manifest(path: &Path) -> Result<Collection, CoreError> {
    let content = std::fs::read_to_string(path)?;
    let collection: Collection = serde_json::from_str(&content)?;
    Ok(collection)
}

/// Write a Collection to a manifest.json file.
/// CRITICAL: `id` and `server_url` must appear as `null` in the output JSON,
/// not be absent. This preserves AstroDX compatibility.
pub fn write_manifest(path: &Path, collection: &Collection) -> Result<(), CoreError> {
    let dir = path.parent().ok_or_else(|| {
        CoreError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Manifest path has no parent directory",
        ))
    })?;
    std::fs::create_dir_all(dir)?;

    // Serialize with pretty printing (2-space indent, matching AstroDX format)
    let json = serde_json::to_string_pretty(collection)?;
    std::fs::write(path, &json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::types::Collection;

    fn manifest_dir() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn test_read_real_manifest() {
        let mai_root = manifest_dir()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("mai");
        let path = mai_root
            .join("collections")
            .join("01. maimai")
            .join("manifest.json");

        let collection = read_manifest(&path).unwrap();
        assert_eq!(collection.name, "01. maimai");
        assert!(collection.id.is_none(), "id should be null");
        assert!(collection.server_url.is_none(), "serverUrl should be null");
        assert!(collection.level_ids.len() >= 60, "Should have 69 levels");
        assert!(collection.level_ids.contains(&"Future".to_string()));
        assert!(collection.level_ids.contains(&"Garden".to_string()));
    }

    #[test]
    fn test_read_second_manifest() {
        let mai_root = manifest_dir()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("mai");
        let path = mai_root
            .join("collections")
            .join("最近在推")
            .join("manifest.json");

        let collection = read_manifest(&path).unwrap();
        assert_eq!(collection.name, "最近在推");
        assert_eq!(collection.level_ids.len(), 15);
    }

    #[test]
    fn test_write_preserves_null_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");

        let collection = Collection {
            name: "Test".into(),
            id: None,
            server_url: None,
            level_ids: vec!["song1".into(), "song2".into()],
        };

        write_manifest(&path, &collection).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        // Must contain "id": null and "server_url": null as explicit JSON fields
        assert!(
            content.contains("\"id\": null"),
            "id: null must be present in JSON.\nContent: {}",
            content
        );
        assert!(
            content.contains("\"server_url\": null"),
            "server_url: null must be present in JSON.\nContent: {}",
            content
        );
    }

    #[test]
    fn test_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");

        let original = Collection {
            name: "Roundtrip".into(),
            id: None,
            server_url: None,
            level_ids: vec!["A".into(), "B".into(), "C".into()],
        };

        write_manifest(&path, &original).unwrap();
        let read_back = read_manifest(&path).unwrap();

        assert_eq!(read_back.name, original.name);
        assert_eq!(read_back.level_ids, original.level_ids);
        assert!(read_back.id.is_none());
        assert!(read_back.server_url.is_none());
    }

    #[test]
    fn test_read_manifest_with_missing_id_field() {
        // Test that a JSON without "id" field still parses correctly (id becomes None)
        let json = r#"{"name":"NoId","level_ids":["song1"]}"#;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");
        std::fs::write(&path, json).unwrap();

        let collection = read_manifest(&path).unwrap();
        assert_eq!(collection.name, "NoId");
        assert!(collection.id.is_none(), "Missing id should default to None");
        assert!(
            collection.server_url.is_none(),
            "Missing server_url should default to None"
        );
    }

    #[test]
    fn test_roundtrip_includes_nulls_after_write() {
        // Write → Read → Write again → verify nulls still present
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");

        let collection = Collection {
            name: "DoubleWrite".into(),
            id: None,
            server_url: None,
            level_ids: vec!["X".into()],
        };

        write_manifest(&path, &collection).unwrap();
        let read = read_manifest(&path).unwrap();
        write_manifest(&path, &read).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(
            content.contains("\"id\": null"),
            "After double write, id:null must remain"
        );
        assert!(
            content.contains("\"server_url\": null"),
            "After double write, server_url:null must remain"
        );
    }
}
