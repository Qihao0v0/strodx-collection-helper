use astrox_core::fs::DataDir;
use astrox_core::index::ChartIndex;
use astrox_core::collection::CollectionManager;
use astrox_core::game::MaiMai;
use astrox_core::import::{import_level, ImportOptions, ImportResult};
use astrox_core::cleanup;
use astrox_core::validate;
use astrox_core::types::{CollectionSummary, ChartMeta, PvFile, CleanupReport, BrokenRef};
use std::sync::Mutex;

struct AppState {
    data_dir: Mutex<Option<String>>,
}

fn get_data_dir(state: &tauri::State<AppState>) -> Result<DataDir, String> {
    let dir = state.data_dir.lock().map_err(|e| e.to_string())?;
    let path = dir.as_ref().ok_or("Data directory not set")?;
    DataDir::new(path).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_data_dir(state: tauri::State<AppState>, path: String) -> Result<(), String> {
    DataDir::new(&path).map_err(|e| e.to_string())?; // validate
    let mut dir = state.data_dir.lock().map_err(|e| e.to_string())?;
    *dir = Some(path);
    Ok(())
}

#[tauri::command]
fn get_charts(state: tauri::State<AppState>) -> Result<Vec<ChartMeta>, String> {
    let data_dir = get_data_dir(&state)?;
    let index = ChartIndex::build(&data_dir, &MaiMai).map_err(|e| e.to_string())?;
    Ok(index.all().to_vec())
}

#[tauri::command]
fn search_charts(state: tauri::State<AppState>, query: String, difficulty: Option<String>) -> Result<Vec<ChartMeta>, String> {
    let data_dir = get_data_dir(&state)?;
    let index = ChartIndex::build(&data_dir, &MaiMai).map_err(|e| e.to_string())?;
    let results: Vec<&ChartMeta> = if let Some(diff) = &difficulty {
        index.filter_by_difficulty(diff).into_iter().filter(|c| {
            c.level_id.to_lowercase().contains(&query.to_lowercase()) || c.title.to_lowercase().contains(&query.to_lowercase())
        }).collect()
    } else {
        index.search(&query)
    };
    Ok(results.into_iter().cloned().collect())
}

#[tauri::command]
fn get_chart_detail(state: tauri::State<AppState>, level_id: String) -> Result<ChartMeta, String> {
    let data_dir = get_data_dir(&state)?;
    let index = ChartIndex::build(&data_dir, &MaiMai).map_err(|e| e.to_string())?;
    index.get(&level_id).cloned().ok_or_else(|| format!("Chart not found: {}", level_id))
}

#[tauri::command]
fn get_collections(state: tauri::State<AppState>) -> Result<Vec<CollectionSummary>, String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.list_all().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_collection_songs(state: tauri::State<AppState>, name: String) -> Result<Vec<String>, String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.get_songs(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_collection(state: tauri::State<AppState>, name: String) -> Result<(), String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.create(&name).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn delete_collection(state: tauri::State<AppState>, name: String) -> Result<(), String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.delete(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_collection(state: tauri::State<AppState>, old_name: String, new_name: String) -> Result<(), String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.rename(&old_name, &new_name).map_err(|e| e.to_string())
}

#[tauri::command]
fn tag_song(state: tauri::State<AppState>, level_id: String, collection: String) -> Result<(), String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.tag(&level_id, &collection).map_err(|e| e.to_string())
}

#[tauri::command]
fn untag_song(state: tauri::State<AppState>, level_id: String, collection: String) -> Result<(), String> {
    let data_dir = get_data_dir(&state)?;
    let mgr = CollectionManager::new(&data_dir);
    mgr.untag(&level_id, &collection).map_err(|e| e.to_string())
}

fn format_import_result(result: &ImportResult) -> String {
    format!(
        "Imported {}: {} files copied, {} skipped",
        result.level_id,
        result.files_copied.len(),
        result.files_skipped.len()
    )
}

#[tauri::command]
fn import_level_cmd(state: tauri::State<AppState>, input_path: String, strip_pv: bool, auto_tag: Option<String>) -> Result<String, String> {
    let data_dir = get_data_dir(&state)?;
    let options = ImportOptions {
        strip_pv,
        auto_tags: auto_tag.into_iter().collect(),
        overwrite: false,
    };
    let result = import_level(&data_dir, std::path::Path::new(&input_path), &options).map_err(|e| e.to_string())?;
    Ok(format_import_result(&result))
}

#[tauri::command]
fn import_levels_cmd(
    state: tauri::State<AppState>,
    input_paths: Vec<String>,
    strip_pv: bool,
    auto_tags: Vec<String>,
    overwrite: bool,
) -> Result<String, String> {
    let data_dir = get_data_dir(&state)?;
    if input_paths.is_empty() {
        return Err("No input selected".into());
    }

    let options = ImportOptions {
        strip_pv,
        auto_tags,
        overwrite,
    };
    let mut lines = Vec::new();
    let mut failed = Vec::new();

    for input_path in &input_paths {
        match import_level(&data_dir, std::path::Path::new(input_path), &options) {
            Ok(result) => lines.push(format_import_result(&result)),
            Err(e) => failed.push(format!("{}: {}", input_path, e)),
        }
    }

    if !failed.is_empty() {
        lines.push(format!("Failed: {}", failed.len()));
        lines.extend(failed);
    }

    Ok(lines.join("\n"))
}

#[tauri::command]
fn scan_pv_cmd(state: tauri::State<AppState>) -> Result<Vec<PvFile>, String> {
    let data_dir = get_data_dir(&state)?;
    cleanup::scan_pv(&data_dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_all_pv_cmd(state: tauri::State<AppState>) -> Result<CleanupReport, String> {
    let data_dir = get_data_dir(&state)?;
    cleanup::delete_all_pv(&data_dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn validate_cmd(state: tauri::State<AppState>) -> Result<Vec<BrokenRef>, String> {
    let data_dir = get_data_dir(&state)?;
    let index = ChartIndex::build(&data_dir, &MaiMai).map_err(|e| e.to_string())?;
    validate::validate_references(&data_dir, &index).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState { data_dir: Mutex::new(Some("../mai".into())) })
        .invoke_handler(tauri::generate_handler![
            set_data_dir, get_charts, search_charts, get_chart_detail,
            get_collections, get_collection_songs,
            create_collection, delete_collection, rename_collection,
            tag_song, untag_song,
            import_level_cmd, import_levels_cmd, scan_pv_cmd, delete_all_pv_cmd, validate_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
