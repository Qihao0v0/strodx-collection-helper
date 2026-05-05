use std::collections::HashMap;
use std::path::Path;

use crate::error::CoreError;
use crate::types::{ChartMeta, Difficulty, DifficultyIndex};

/// Parse a maidata.txt file into a ChartMeta struct.
///
/// # Arguments
/// * `level_id` - The canonical folder name (e.g. "Future", "[光] Reach For The Stars")
/// * `file_path` - Path to the maidata.txt file
///
/// # Returns
/// Parsed `ChartMeta` on success, or a `CoreError` on failure.
pub fn parse_maidata(level_id: &str, file_path: &Path) -> Result<ChartMeta, CoreError> {
    let raw = std::fs::read_to_string(file_path)?;

    // Strip UTF-8 BOM if present
    let content = raw.strip_prefix('\u{FEFF}').unwrap_or(&raw);

    // Normalize CRLF to LF
    let content = content.replace("\r\n", "\n");

    let mut title: Option<String> = None;
    let mut artist = String::new();
    let mut whole_bpm: Option<f64> = None;
    let mut difficulties: HashMap<DifficultyIndex, Difficulty> = HashMap::new();
    let mut charters: HashMap<DifficultyIndex, String> = HashMap::new();
    let mut extra: HashMap<String, String> = HashMap::new();

    for line in content.lines() {
        let line = line.trim();
        if !line.starts_with('&') {
            continue;
        }

        // Split at first '=' → key (without &), value
        let rest = &line[1..]; // strip leading '&'
        let eq_pos = match rest.find('=') {
            Some(pos) => pos,
            None => continue, // malformed, skip
        };

        let key = &rest[..eq_pos];
        let value = &rest[eq_pos + 1..];

        match key {
            "title" => {
                title = Some(value.to_string());
            }
            "artist" => {
                artist = value.to_string();
            }
            "wholebpm" => {
                whole_bpm = value.parse::<f64>().ok();
            }
            k if k.starts_with("lv_") => {
                if let Some(idx) = DifficultyIndex::from_key(k) {
                    difficulties.insert(idx, Difficulty(value.to_string()));
                }
                // else: lv_0 or lv_8 → treat as unknown/extra
            }
            k if k.starts_with("des_") => {
                // Only des_4, des_5, des_6 are charter names
                if let Some(idx) = difficulty_index_from_des_key(k) {
                    if !value.is_empty() {
                        charters.insert(idx, value.to_string());
                    }
                } else {
                    // des_1, des_2, des_3, des_7, or plain "des" → extra
                    extra.insert(k.to_string(), value.to_string());
                }
            }
            k if k.starts_with("inote_") => {
                // inote_N fields are chart data — we only note that the
                // difficulty exists (parsed from lv_N). Skip content.
                // If inote_N exists but lv_N doesn't, we skip entirely.
            }
            _ => {
                // Unknown/extra field
                extra.insert(key.to_string(), value.to_string());
            }
        }
    }

    // Fallback title: use level_id if &title was absent
    let title = title.unwrap_or_else(|| level_id.to_string());

    // Sort difficulties and charters into BTreeMaps
    let difficulties: std::collections::BTreeMap<_, _> = difficulties.into_iter().collect();
    let charters: std::collections::BTreeMap<_, _> = charters.into_iter().collect();

    Ok(ChartMeta {
        level_id: level_id.to_string(),
        title,
        artist,
        whole_bpm,
        difficulties,
        charters,
        extra,
    })
}

/// Convert "des_4" → Some(Lv4), "des_5" → Some(Lv5), "des_6" → Some(Lv6).
/// Any other des_N key (including "des" without _N) returns None.
fn difficulty_index_from_des_key(key: &str) -> Option<DifficultyIndex> {
    match key {
        "des_4" => Some(DifficultyIndex::Lv4),
        "des_5" => Some(DifficultyIndex::Lv5),
        "des_6" => Some(DifficultyIndex::Lv6),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    /// Construct path to the real mai/levels/ directory relative to CARGO_MANIFEST_DIR.
    fn levels_dir() -> PathBuf {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../mai/levels"))
    }

    fn maidata_path(folder: &str) -> PathBuf {
        levels_dir().join(folder).join("maidata.txt")
    }

    // ── Test 1: Future ────────────────────────────────────────────────────

    #[test]
    fn test_parse_future() {
        let path = maidata_path("Future");
        let meta = parse_maidata("Future", &path).expect("parse Future");

        assert_eq!(meta.level_id, "Future");
        assert_eq!(meta.title, "Future");
        assert_eq!(meta.artist, "★STAR GUiTAR [cover]");
        assert_eq!(meta.whole_bpm, Some(130.0));

        // lv_1=3, lv_2=7, lv_3=7+, lv_4=9, lv_5=10+, lv_6=12+
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv1)
                .map(|d| d.as_str()),
            Some("3")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv2)
                .map(|d| d.as_str()),
            Some("7")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv3)
                .map(|d| d.as_str()),
            Some("7+")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv4)
                .map(|d| d.as_str()),
            Some("9")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv5)
                .map(|d| d.as_str()),
            Some("10+")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv6)
                .map(|d| d.as_str()),
            Some("12+")
        );
        // No Lv7 in Future
        assert!(meta.difficulties.get(&DifficultyIndex::Lv7).is_none());

        // Charter names
        assert_eq!(
            meta.charters.get(&DifficultyIndex::Lv4).map(|s| s.as_str()),
            Some("maimai TEAM")
        );
        assert_eq!(
            meta.charters.get(&DifficultyIndex::Lv5).map(|s| s.as_str()),
            Some("譜面-100号")
        );
        assert_eq!(
            meta.charters.get(&DifficultyIndex::Lv6).map(|s| s.as_str()),
            Some("はっぴー")
        );

        // Extra fields (demo_seek, demo_len — unknown &-keys go to extra)
        assert_eq!(meta.extra.get("demo_seek").map(|s| s.as_str()), Some("16"));
        assert_eq!(meta.extra.get("demo_len").map(|s| s.as_str()), Some("14"));
    }

    // ── Test 2: DX variant ────────────────────────────────────────────────

    #[test]
    fn test_parse_dx_variant() {
        let path = maidata_path("[光] Reach For The Stars");
        let meta = parse_maidata("[光] Reach For The Stars", &path).expect("parse DX variant");

        // level_id from parameter, NOT from &title
        assert_eq!(meta.level_id, "[光] Reach For The Stars");
        // &title is "[宴] Reach For The Stars" — different from level_id
        assert_eq!(meta.title, "[宴] Reach For The Stars");
        assert_eq!(
            meta.artist,
            "大谷智哉, Jean Paul Makhlouf of Cash Cash「ソニック カラーズ」"
        );

        // lv_7="光" — stored as string Difficulty
        let lv7 = meta
            .difficulties
            .get(&DifficultyIndex::Lv7)
            .expect("lv_7 should exist");
        assert_eq!(lv7.as_str(), "光");
        // No other difficulty indices
        assert!(meta.difficulties.get(&DifficultyIndex::Lv1).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv2).is_none());
    }

    // ── Test 3: Non-contiguous levels ─────────────────────────────────────

    #[test]
    fn test_parse_non_contiguous() {
        let path = maidata_path("ド屑");
        let meta = parse_maidata("ド屑", &path).expect("parse non-contiguous");

        // Only lv_5=13 exists
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv5)
                .map(|d| d.as_str()),
            Some("13")
        );
        assert!(meta.difficulties.get(&DifficultyIndex::Lv1).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv2).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv3).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv4).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv6).is_none());
        assert!(meta.difficulties.get(&DifficultyIndex::Lv7).is_none());
    }

    // ── Test 4: Skips Lv1 ─────────────────────────────────────────────────

    #[test]
    fn test_parse_skips_levels() {
        let path = maidata_path("Metamorphosism");
        let meta = parse_maidata("Metamorphosism", &path).expect("parse skips levels");

        // No lv_1
        assert!(meta.difficulties.get(&DifficultyIndex::Lv1).is_none());
        // lv_2=6, lv_3=8, lv_4=12+, lv_5=14+
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv2)
                .map(|d| d.as_str()),
            Some("6")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv3)
                .map(|d| d.as_str()),
            Some("8")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv4)
                .map(|d| d.as_str()),
            Some("12+")
        );
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv5)
                .map(|d| d.as_str()),
            Some("14+")
        );
        // Charter names
        assert_eq!(
            meta.charters.get(&DifficultyIndex::Lv4).map(|s| s.as_str()),
            Some("翠楼屋")
        );
        assert_eq!(
            meta.charters.get(&DifficultyIndex::Lv5).map(|s| s.as_str()),
            Some("はっぴー")
        );
    }

    // ── Test 5: Extra fields ──────────────────────────────────────────────

    #[test]
    fn test_parse_extra_fields() {
        let path = maidata_path("源平大戦絵巻テーマソング");
        let meta = parse_maidata("源平大戦絵巻テーマソング", &path).expect("parse extra fields");

        // Unknown &-keys present in this file go into extra
        assert!(!meta.extra.is_empty(), "extra HashMap should not be empty");
        assert_eq!(meta.extra.get("first").map(|s| s.as_str()), Some("0"));
        // &des= (without _N) → extra, not charters
        assert_eq!(meta.extra.get("des").map(|s| s.as_str()), Some(""));
        assert_eq!(meta.extra.get("demo_seek").map(|s| s.as_str()), Some("46"));
        assert_eq!(meta.extra.get("demo_len").map(|s| s.as_str()), Some("14"));

        // Known fields should NOT leak into extra
        assert!(meta.extra.get("title").is_none());
        assert!(meta.extra.get("artist").is_none());
        assert!(meta.extra.get("wholebpm").is_none());
    }

    // ── Test 6: Missing file ──────────────────────────────────────────────

    #[test]
    fn test_missing_file() {
        let path = levels_dir()
            .join("nonexistent_song_xyz")
            .join("maidata.txt");
        let result = parse_maidata("nonexistent_song_xyz", &path);
        assert!(result.is_err());
        match result {
            Err(CoreError::Io(_)) => {} // expected
            other => panic!("Expected CoreError::Io, got {:?}", other),
        }
    }

    // ── Test 7: level_id is NOT &title ────────────────────────────────────

    #[test]
    fn test_level_id_not_title() {
        let path = maidata_path("[光] Reach For The Stars");
        let meta = parse_maidata("[光] Reach For The Stars", &path).expect("parse level_id test");

        // The &title in this file is "[宴] Reach For The Stars"
        assert_ne!(meta.level_id, meta.title);
        assert_eq!(meta.level_id, "[光] Reach For The Stars");
        assert_eq!(meta.title, "[宴] Reach For The Stars");
    }

    // ── Test 8: Difficulty is a string ────────────────────────────────────

    #[test]
    fn test_difficulty_is_string() {
        let path = maidata_path("[光] Reach For The Stars");
        let meta =
            parse_maidata("[光] Reach For The Stars", &path).expect("parse difficulty string");

        // lv_7="光" must be stored as Difficulty("光"), not as a number
        let lv7 = meta
            .difficulties
            .get(&DifficultyIndex::Lv7)
            .expect("lv_7 should exist");
        assert_eq!(lv7.as_str(), "光");
        // Verify it IS the Difficulty type, not a numeric parse
        assert_eq!(lv7, &Difficulty("光".to_string()));
    }

    // ── Test 9 (bonus): BOM + CRLF handling ───────────────────────────────

    #[test]
    fn test_bom_crlf() {
        // Create a temporary file with BOM + CRLF.
        let mut tmp = tempfile::NamedTempFile::new().expect("create temp file");
        // UTF-8 BOM: EF BB BF → \u{FEFF}
        let content = "\u{FEFF}&title=BOMTest\r\n&artist=Tester\r\n&wholebpm=999\r\n&lv_1=1\r\n";
        tmp.write_all(content.as_bytes()).expect("write temp file");
        tmp.flush().expect("flush");

        let meta = parse_maidata("BOMTest", tmp.path()).expect("parse BOM+CRLF");
        assert_eq!(meta.title, "BOMTest");
        assert_eq!(meta.artist, "Tester");
        assert_eq!(meta.whole_bpm, Some(999.0));
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv1)
                .map(|d| d.as_str()),
            Some("1")
        );
    }

    // ── Test 10 (bonus): Missing title falls back to level_id ─────────────

    #[test]
    fn test_missing_title_fallback() {
        let mut tmp = tempfile::NamedTempFile::new().expect("create temp file");
        let content = "&artist=NoTitle\n&lv_1=5\n";
        tmp.write_all(content.as_bytes()).expect("write temp file");
        tmp.flush().expect("flush");

        let meta = parse_maidata("fallback_folder", tmp.path()).expect("parse no-title");
        assert_eq!(meta.title, "fallback_folder");
        assert_eq!(meta.artist, "NoTitle");
        assert_eq!(meta.level_id, "fallback_folder");
    }

    // ── Test 11 (bonus): Empty inote lines don't affect parsing ───────────

    #[test]
    fn test_empty_inote_silently_skipped() {
        let mut tmp = tempfile::NamedTempFile::new().expect("create temp file");
        let content =
            "&title=SkipInote\n&artist=Test\n&lv_3=7+\n&inote_3=(130.0){1},,,\n{4},8,,8,\nE\n";
        tmp.write_all(content.as_bytes()).expect("write temp file");
        tmp.flush().expect("flush");

        let meta = parse_maidata("SkipInote", tmp.path()).expect("parse inote");
        // lv_3 should be parsed despite inote_3 content
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv3)
                .map(|d| d.as_str()),
            Some("7+")
        );
        // inote content should NOT be in difficulties or anywhere unexpected
        assert!(meta.difficulties.get(&DifficultyIndex::Lv1).is_none());
    }

    // ── Test 12 (bonus): lv_0 and lv_8 ignored ───────────────────────────

    #[test]
    fn test_invalid_lv_ignored() {
        let mut tmp = tempfile::NamedTempFile::new().expect("create temp file");
        let content = "&title=Test\n&artist=X\n&lv_0=0\n&lv_8=8\n&lv_1=3\n";
        tmp.write_all(content.as_bytes()).expect("write temp file");
        tmp.flush().expect("flush");

        let meta = parse_maidata("Test", tmp.path()).expect("parse invalid lv");
        // lv_1=3 should be parsed
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv1)
                .map(|d| d.as_str()),
            Some("3")
        );
        // lv_0 and lv_8 should not appear as DifficultyIndex (no such variant)
        assert!(meta.difficulties.get(&DifficultyIndex::Lv7).is_none());
        assert_eq!(meta.difficulties.len(), 1);
    }

    // ── Test 13 (bonus): Malformed lines silently skipped ─────────────────

    #[test]
    fn test_malformed_lines_skipped() {
        let mut tmp = tempfile::NamedTempFile::new().expect("create temp file");
        let content =
            "&title=Test\n&artist=X\n&lv_1=3\nthis line is not a &-line\n&broken_no_equals\n&\n\n";
        tmp.write_all(content.as_bytes()).expect("write temp file");
        tmp.flush().expect("flush");

        let meta = parse_maidata("Test", tmp.path()).expect("parse malformed");
        assert_eq!(meta.title, "Test");
        assert_eq!(meta.artist, "X");
        assert_eq!(
            meta.difficulties
                .get(&DifficultyIndex::Lv1)
                .map(|d| d.as_str()),
            Some("3")
        );
    }
}
