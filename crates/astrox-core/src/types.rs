use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Difficulty level value. Can be numeric ("3", "7+") or string ("光", "即").
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Difficulty(pub String);

impl Difficulty {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Chart difficulty index (1=Basic through 7=DX variant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DifficultyIndex {
    Lv1 = 1,
    Lv2 = 2,
    Lv3 = 3,
    Lv4 = 4,
    Lv5 = 5,
    Lv6 = 6,
    Lv7 = 7,
}

impl DifficultyIndex {
    /// Parse from "lv_N" key string (e.g., "lv_1" → Lv1, "lv_7" → Lv7).
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "lv_1" => Some(Self::Lv1),
            "lv_2" => Some(Self::Lv2),
            "lv_3" => Some(Self::Lv3),
            "lv_4" => Some(Self::Lv4),
            "lv_5" => Some(Self::Lv5),
            "lv_6" => Some(Self::Lv6),
            "lv_7" => Some(Self::Lv7),
            _ => None,
        }
    }

    /// Human-readable difficulty name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Lv1 => "Basic",
            Self::Lv2 => "Advanced",
            Self::Lv3 => "Expert",
            Self::Lv4 => "Master",
            Self::Lv5 => "Re:Master",
            Self::Lv6 => "Re:Master 2",
            Self::Lv7 => "DX",
        }
    }
}

/// Parsed chart metadata from a maidata.txt file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartMeta {
    /// Path from levels/ root to the chart folder
    pub level_id: String,
    /// Song title from &title
    pub title: String,
    /// Artist from &artist
    pub artist: String,
    /// Overall BPM from &wholebpm (optional)
    pub whole_bpm: Option<f64>,
    /// Difficulty levels: index → value (e.g., Lv3 → "7+")
    pub difficulties: BTreeMap<DifficultyIndex, Difficulty>,
    /// Charter names: index → name (e.g., Lv4 → "maimai TEAM")
    pub charters: BTreeMap<DifficultyIndex, String>,
    /// Extra metadata fields (&shortid, &genre, &cabinet, &version, ...)
    pub extra: HashMap<String, String>,
}

/// A tag collection (manifest.json).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default, alias = "serverUrl")]
    pub server_url: Option<String>,
    #[serde(alias = "levelIds")]
    pub level_ids: Vec<String>,
}

/// Lightweight collection summary for list display.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionSummary {
    pub name: String,
    pub song_count: usize,
}

/// A broken reference: a levelId in a collection manifest that doesn't exist in levels/.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokenRef {
    pub collection_name: String,
    pub broken_level_id: String,
}

/// Result of a pv.mp4 scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PvFile {
    pub level_id: String,
    pub path: String,
    pub size: u64,
}

/// Result of a pv.mp4 cleanup operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupReport {
    pub files_deleted: usize,
    pub bytes_freed: u64,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn test_difficulty_index_from_key() {
        assert_eq!(
            DifficultyIndex::from_key("lv_1"),
            Some(DifficultyIndex::Lv1)
        );
        assert_eq!(
            DifficultyIndex::from_key("lv_7"),
            Some(DifficultyIndex::Lv7)
        );
        assert_eq!(DifficultyIndex::from_key("lv_8"), None);
        assert_eq!(DifficultyIndex::from_key("lv_0"), None);
    }

    #[test]
    fn test_difficulty_ordering() {
        // "12+" should sort after "12"
        let a = Difficulty("12".into());
        let b = Difficulty("12+".into());
        // Basic string comparison: "12" < "12+" is true
        assert!(a < b);
    }

    #[test]
    fn test_chart_meta_serialization_roundtrip() {
        let meta = ChartMeta {
            level_id: "Future".into(),
            title: "Future".into(),
            artist: "★STAR GUiTAR".into(),
            whole_bpm: Some(130.0),
            difficulties: {
                let mut m = BTreeMap::new();
                m.insert(DifficultyIndex::Lv3, Difficulty("7+".into()));
                m
            },
            charters: BTreeMap::new(),
            extra: HashMap::new(),
        };

        let json = serde_json::to_string(&meta).unwrap();
        let decoded: ChartMeta = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.level_id, "Future");
        assert_eq!(
            decoded
                .difficulties
                .get(&DifficultyIndex::Lv3)
                .unwrap()
                .as_str(),
            "7+"
        );
    }

    #[test]
    fn test_collection_null_fields_preserved() {
        let coll = Collection {
            name: "Test".into(),
            id: None,
            server_url: None,
            level_ids: vec!["song1".into()],
        };

        let json = serde_json::to_string(&coll).unwrap();
        // id and server_url must appear in JSON as null
        assert!(json.contains("\"id\":null"));
        assert!(json.contains("\"server_url\":null"));

        let decoded: Collection = serde_json::from_str(&json).unwrap();
        assert!(decoded.id.is_none());
        assert!(decoded.server_url.is_none());
    }

    #[test]
    fn test_difficulty_index_display_name() {
        assert_eq!(DifficultyIndex::Lv1.display_name(), "Basic");
        assert_eq!(DifficultyIndex::Lv3.display_name(), "Expert");
        assert_eq!(DifficultyIndex::Lv7.display_name(), "DX");
    }
}
