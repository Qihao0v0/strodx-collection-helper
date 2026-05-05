use crate::error::CoreError;
use crate::fs::DataDir;
use crate::types::ChartMeta;
use std::path::Path;

pub trait Game {
    fn name(&self) -> &str;
    fn parse_maidata(&self, level_id: &str, file_path: &Path) -> Result<ChartMeta, CoreError>;
    fn validate_levels_path(&self, _data_dir: &DataDir) -> Result<(), CoreError> {
        Ok(())
    }
}

pub struct MaiMai;

impl Game for MaiMai {
    fn name(&self) -> &str {
        "maimai"
    }
    fn parse_maidata(&self, level_id: &str, file_path: &Path) -> Result<ChartMeta, CoreError> {
        crate::parser::parse_maidata(level_id, file_path)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn test_maimai_name() {
        assert_eq!(MaiMai.name(), "maimai");
    }

    #[test]
    fn test_maimai_parse_real_file() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");
        let fp = mai_path.join("levels").join("Future").join("maidata.txt");
        let meta = MaiMai.parse_maidata("Future", &fp).unwrap();
        assert_eq!(meta.level_id, "Future");
    }

    #[test]
    fn test_maimai_dx_variant_via_trait() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mai_path = manifest_dir.parent().unwrap().parent().unwrap().join("mai");
        let fp = mai_path
            .join("levels")
            .join("[光] Reach For The Stars")
            .join("maidata.txt");
        let meta = MaiMai
            .parse_maidata("[光] Reach For The Stars", &fp)
            .unwrap();
        assert_eq!(meta.level_id, "[光] Reach For The Stars");
    }
}
