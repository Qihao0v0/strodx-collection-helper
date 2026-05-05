use crate::error::CoreError;
use crate::fs::DataDir;
use crate::types::ChartMeta;
use std::collections::HashMap;

pub struct ChartIndex {
    charts: Vec<ChartMeta>,
    by_id: HashMap<String, usize>,
}

impl ChartIndex {
    pub fn build(data_dir: &DataDir, game: &dyn crate::game::Game) -> Result<Self, CoreError> {
        let level_names = data_dir.list_levels()?;
        let mut charts = Vec::with_capacity(level_names.len());
        let mut by_id = HashMap::with_capacity(level_names.len());
        for name in &level_names {
            let level_path = data_dir.level_path(name);
            let maidata_path = level_path.join("maidata.txt");
            match game.parse_maidata(name, &maidata_path) {
                Ok(meta) => {
                    by_id.insert(name.clone(), charts.len());
                    charts.push(meta);
                }
                Err(e) => {
                    eprintln!("Warning: Failed to parse {}: {}", name, e);
                }
            }
        }
        Ok(Self { charts, by_id })
    }

    pub fn all(&self) -> &[ChartMeta] {
        &self.charts
    }
    pub fn len(&self) -> usize {
        self.charts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.charts.is_empty()
    }

    pub fn get(&self, level_id: &str) -> Option<&ChartMeta> {
        self.by_id.get(level_id).map(|&i| &self.charts[i])
    }

    pub fn search(&self, query: &str) -> Vec<&ChartMeta> {
        let query_lower = query.to_lowercase();
        self.charts
            .iter()
            .filter(|c| {
                c.level_id.to_lowercase().contains(&query_lower)
                    || c.title.to_lowercase().contains(&query_lower)
                    || c.artist.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    pub fn filter_by_difficulty(&self, level: &str) -> Vec<&ChartMeta> {
        self.charts
            .iter()
            .filter(|c| c.difficulties.values().any(|d| d.as_str() == level))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::game::MaiMai;
    use std::fs;

    fn create_temp_data_dir() -> (tempfile::TempDir, DataDir) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("levels")).unwrap();
        fs::create_dir(dir.path().join("collections")).unwrap();
        let data_dir = DataDir::new(dir.path()).unwrap();
        (dir, data_dir)
    }

    fn create_level(
        dir: &std::path::Path,
        name: &str,
        title: &str,
        artist: &str,
        bpm: f64,
        lvs: &[(&str, &str)],
    ) {
        let level_dir = dir.join("levels").join(name);
        fs::create_dir(&level_dir).unwrap();
        let mut content = format!("&title={}\n&artist={}\n&wholebpm={}\n", title, artist, bpm);
        for (lv_key, lv_val) in lvs {
            content.push_str(&format!("&{}={}\n", lv_key, lv_val));
        }
        fs::write(level_dir.join("maidata.txt"), content).unwrap();
    }

    #[test]
    fn test_build_from_temp_dir() {
        let (dir, data_dir) = create_temp_data_dir();
        create_level(
            dir.path(),
            "SongA",
            "Song A",
            "Artist A",
            140.0,
            &[("lv_1", "3"), ("lv_2", "7")],
        );
        create_level(
            dir.path(),
            "SongB",
            "Song B",
            "Artist B",
            160.0,
            &[("lv_3", "9+"), ("lv_4", "12+")],
        );
        create_level(
            dir.path(),
            "SongC",
            "Song C",
            "Artist C",
            120.0,
            &[("lv_5", "13")],
        );
        fs::create_dir(dir.path().join("levels").join("Broken")).unwrap();
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();
        assert_eq!(index.len(), 3);
        assert!(index.get("SongA").is_some());
        assert!(index.get("Broken").is_none());
    }

    #[test]
    fn test_search() {
        let (dir, data_dir) = create_temp_data_dir();
        create_level(
            dir.path(),
            "Future",
            "Future",
            "STAR",
            130.0,
            &[("lv_1", "3")],
        );
        create_level(
            dir.path(),
            "StarFuture",
            "Star Future",
            "GUiTAR",
            150.0,
            &[("lv_1", "5")],
        );
        create_level(
            dir.path(),
            "Garden",
            "Garden",
            "Other",
            100.0,
            &[("lv_1", "2")],
        );
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();
        let results = index.search("Future");
        assert_eq!(results.len(), 2);
        let results = index.search("garden");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].level_id, "Garden");
        let results = index.search("nonexistent");
        assert!(results.is_empty());
    }

    #[test]
    fn test_filter_by_difficulty() {
        let (dir, data_dir) = create_temp_data_dir();
        create_level(dir.path(), "Easy", "Easy", "A", 100.0, &[("lv_1", "2")]);
        create_level(
            dir.path(),
            "Hard",
            "Hard",
            "B",
            200.0,
            &[("lv_1", "3"), ("lv_4", "12+")],
        );
        create_level(
            dir.path(),
            "Expert",
            "Expert",
            "C",
            180.0,
            &[("lv_3", "12"), ("lv_5", "13+")],
        );
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();
        let results = index.filter_by_difficulty("12+");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].level_id, "Hard");
        let results = index.filter_by_difficulty("99");
        assert!(results.is_empty());
    }

    #[test]
    fn test_all_and_len() {
        let (dir, data_dir) = create_temp_data_dir();
        create_level(dir.path(), "A", "A", "A", 100.0, &[]);
        create_level(dir.path(), "B", "B", "B", 100.0, &[]);
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();
        assert_eq!(index.len(), 2);
        assert!(!index.is_empty());
        assert_eq!(index.all().len(), 2);
    }

    #[test]
    fn test_build_from_real_mai_data() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");
        let data_dir = DataDir::new(&mai_path).unwrap();
        let index = ChartIndex::build(&data_dir, &MaiMai).unwrap();
        assert!(index.len() >= 70);
        assert!(index.get("Future").is_some());
        assert!(index.get("[光] Reach For The Stars").is_some());
    }
}
