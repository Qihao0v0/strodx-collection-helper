import { useQuery } from "@tanstack/react-query";
import { useDataDir } from "../contexts/DataContext";
import { invoke } from "@tauri-apps/api/core";

export interface CollectionSummary {
  name: string;
  song_count: number;
}

async function fetchCollections(dataDir: string): Promise<CollectionSummary[]> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("get_collections");
}

export function useCollections() {
  const { dataDir } = useDataDir();
  return useQuery({
    queryKey: ["collections", dataDir],
    queryFn: () => fetchCollections(dataDir),
    enabled: Boolean(dataDir),
  });
}

export async function createCollection(dataDir: string, name: string): Promise<void> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("create_collection", { name });
}

export async function deleteCollection(dataDir: string, name: string): Promise<void> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("delete_collection", { name });
}

export async function getCollectionSongs(dataDir: string, name: string): Promise<string[]> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("get_collection_songs", { name });
}

export async function renameCollection(dataDir: string, oldName: string, newName: string): Promise<void> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("rename_collection", { oldName, newName });
}

export async function tagSong(dataDir: string, levelId: string, collection: string): Promise<void> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("tag_song", { levelId, collection });
}

export async function untagSong(dataDir: string, levelId: string, collection: string): Promise<void> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("untag_song", { levelId, collection });
}

export async function importLevel(dataDir: string, inputPath: string, stripPv: boolean, autoTag?: string): Promise<string> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("import_level_cmd", { inputPath, stripPv, autoTag: autoTag || null });
}

export async function importLevels(
  dataDir: string,
  inputPaths: string[],
  stripPv: boolean,
  autoTags: string[],
  overwrite: boolean,
): Promise<string> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("import_levels_cmd", { inputPaths, stripPv, autoTags, overwrite });
}

export interface PvFileInfo { level_id: string; path: string; size: number; }
export interface CleanupReport { files_deleted: number; bytes_freed: number; }

export async function scanPv(dataDir: string): Promise<PvFileInfo[]> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("scan_pv_cmd");
}

export async function deleteAllPv(dataDir: string): Promise<CleanupReport> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("delete_all_pv_cmd");
}
