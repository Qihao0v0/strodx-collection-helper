import { useState } from "react";
import { Outlet, useMatch } from "react-router-dom";
import { open } from "@tauri-apps/plugin-dialog";
import { useQueries, useQueryClient } from "@tanstack/react-query";
import { useCollections, createCollection, deleteCollection, renameCollection, importLevel, scanPv, deleteAllPv, getCollectionSongs, tagSong, untagSong } from "../../hooks/useCollections";
import { useCharts } from "../../hooks/useCharts";
import { useDataDir } from "../../contexts/DataContext";
import { TagSidebar } from "../TagSidebar/TagSidebar";
import { SearchBar } from "../SearchBar/SearchBar";
import { ChartList } from "../ChartList/ChartList";
import { ChartCardProps } from "../ChartCard/ChartCard";
import { ImportWizard } from "../ImportWizard/ImportWizard";
import { CleanupPanel } from "../CleanupPanel/CleanupPanel";
import "./Layout.css";

export function Layout() {
  const [selectedTag, setSelectedTag] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchDiff, setSearchDiff] = useState<string | undefined>();
  const [showImport, setShowImport] = useState(false);
  const [showCleanup, setShowCleanup] = useState(false);
  const [quickTagMode, setQuickTagMode] = useState(false);
  const [quickTagName, setQuickTagName] = useState<string | null>(null);

  const { dataDir, setDataDir } = useDataDir();
  const queryClient = useQueryClient();
  const isDetailRoute = Boolean(useMatch("/song/:levelId"));
  const { data: collections = [], refetch: refetchCollections } = useCollections();
  const { data: charts = [], isLoading, error } = useCharts();
  const collectionSongQueries = useQueries({
    queries: collections.map(c => ({
      queryKey: ["collection-songs", dataDir, c.name],
      queryFn: () => getCollectionSongs(dataDir, c.name),
      enabled: Boolean(dataDir),
    })),
  });

  const chooseDataDir = async () => {
    try {
      const selected = await open({
        directory: true,
        title: "Select data directory (must contain levels/ and collections/)",
      });
      if (selected && typeof selected === "string") {
        setDataDir(selected);
      }
    } catch (e) {
      console.error("Failed to open data directory picker:", e);
      alert(`Failed to open directory picker: ${e}`);
    }
  };

  const tags = collections.map(c => ({ name: c.name, songCount: c.song_count }));
  const tagSongs = new Map<string, string[]>();
  collections.forEach((collection, index) => {
    tagSongs.set(collection.name, collectionSongQueries[index]?.data ?? []);
  });

  const filteredCharts: ChartCardProps[] = charts
    .filter(c => {
      if (selectedTag) {
        return (tagSongs.get(selectedTag) ?? []).includes(c.level_id);
      }
      if (searchQuery) {
        const q = searchQuery.toLowerCase();
        return c.level_id.toLowerCase().includes(q) || c.title.toLowerCase().includes(q) || c.artist.toLowerCase().includes(q);
      }
      if (searchDiff) {
        return Object.values(c.difficulties).includes(searchDiff);
      }
      return true;
    })
    .map(c => ({
      levelId: c.level_id,
      title: c.title,
      artist: c.artist,
      difficulties: c.difficulties,
      tags: collections
        .filter(collection => (tagSongs.get(collection.name) ?? []).includes(c.level_id))
        .map(collection => collection.name),
      onClick: quickTagMode ? (levelId: string) => handleQuickTagChart(levelId) : undefined,
      quickTagName: quickTagMode ? quickTagName : null,
    }));

  const refreshTagData = () => {
    refetchCollections();
    queryClient.invalidateQueries({ queryKey: ["collection-songs", dataDir] });
    queryClient.invalidateQueries({ queryKey: ["chart-tags", dataDir] });
  };

  const handleSelectTag = (name: string | null) => {
    if (quickTagMode) {
      if (name) setQuickTagName(name);
      return;
    }
    setSelectedTag(name);
  };

  const handleToggleQuickTagMode = () => {
    setQuickTagMode(current => {
      const next = !current;
      if (!next) setQuickTagName(null);
      if (next) setSelectedTag(null);
      return next;
    });
  };

  const handleQuickTagChart = async (levelId: string) => {
    if (!quickTagName) {
      alert("Select a tag first.");
      return;
    }

    const songs = tagSongs.get(quickTagName) ?? [];
    try {
      if (songs.includes(levelId)) {
        await untagSong(dataDir, levelId, quickTagName);
      } else {
        await tagSong(dataDir, levelId, quickTagName);
      }
      refreshTagData();
    } catch (e) {
      console.error("Failed to update tag:", e);
      alert(`Failed to update tag: ${e}`);
    }
  };

  const handleCreateTag = async (name: string) => {
    try {
      await createCollection(dataDir, name);
      refreshTagData();
    } catch (e) {
      console.error("Failed to create tag:", e);
      alert(`Failed to create tag: ${e}`);
    }
  };

  const handleRenameTag = async (oldName: string, newName: string) => {
    try {
      await renameCollection(dataDir, oldName, newName);
      if (quickTagName === oldName) setQuickTagName(newName);
      refreshTagData();
    } catch (e) {
      console.error("Failed to rename tag:", e);
      alert(`Failed to rename tag: ${e}`);
    }
  };

  const handleDeleteTag = async (name: string) => {
    if (!confirm(`Delete tag "${name}"? This removes the collection, not the chart files.`)) return;
    try {
      await deleteCollection(dataDir, name);
      if (selectedTag === name) setSelectedTag(null);
      if (quickTagName === name) setQuickTagName(null);
      refreshTagData();
    } catch (e) {
      console.error("Failed to delete tag:", e);
      alert(`Failed to delete tag: ${e}`);
    }
  };

  const handleImport = async (inputPath: string, options: { stripPv: boolean; autoTag?: string; overwrite: boolean }) => {
    try {
      const result = await importLevel(dataDir, inputPath, options.stripPv, options.autoTag);
      alert(`Import: ${result}`);
      refetchCollections();
      queryClient.invalidateQueries({ queryKey: ["charts", dataDir] });
      queryClient.invalidateQueries({ queryKey: ["collection-songs", dataDir] });
    } catch (e: any) {
      alert(`Import failed: ${e}`);
    }
    setShowImport(false);
  };

  const handleCleanupScan = async () => {
    try {
      return await scanPv(dataDir);
    } catch (e: any) {
      alert(`Scan failed: ${e}`);
      return [];
    }
  };

  const handleCleanupDelete = async () => {
    try {
      const report = await deleteAllPv(dataDir);
      queryClient.invalidateQueries({ queryKey: ["charts", dataDir] });
      return report;
    } catch (e: any) {
      alert(`Delete failed: ${e}`);
      return { files_deleted: 0, bytes_freed: 0 };
    }
  };

  return (
    <div className="layout">
      <aside className="sidebar">
        <div className="data-dir-section">
          <div className="data-dir-label" title={dataDir}>
            📁 {dataDir.length > 30 ? '...' + dataDir.slice(-27) : dataDir}
          </div>
          <button
            className="data-dir-btn"
            onClick={chooseDataDir}
          >
            Browse
          </button>
        </div>
        <TagSidebar
          tags={tags}
          selectedTag={selectedTag}
          onSelectTag={handleSelectTag}
          onCreateTag={handleCreateTag}
          onRenameTag={handleRenameTag}
          onDeleteTag={handleDeleteTag}
          quickTagMode={quickTagMode}
          quickTagName={quickTagName}
          onToggleQuickTagMode={handleToggleQuickTagMode}
        />
        <div className="sidebar-actions">
          <button className="action-btn" onClick={() => setShowImport(true)}>Import</button>
          <button className="action-btn" onClick={() => setShowCleanup(true)}>Clean pv.mp4</button>
        </div>
      </aside>
      <main className="content">
        {!dataDir ? (
          <div className="no-data-dir">
            <h2>Welcome to AstroDX Collection Helper</h2>
            <p>Select a data directory to get started.</p>
            <button
              className="action-btn primary"
              onClick={chooseDataDir}
            >
              Choose Data Directory
            </button>
          </div>
        ) : isDetailRoute ? (
          <Outlet />
        ) : (
          <>
            <SearchBar onSearch={(q, d) => { setSearchQuery(q); setSearchDiff(d); }} />
            <ChartList
              charts={filteredCharts}
              loading={isLoading}
              error={error?.message || null}
            />
          </>
        )}
      </main>
      {showImport && (
        <ImportWizard
          onImport={handleImport}
          onClose={() => setShowImport(false)}
          existingTags={tags.map(t => t.name)}
        />
      )}
      {showCleanup && (
        <CleanupPanel
          onScan={handleCleanupScan}
          onDelete={handleCleanupDelete}
          onClose={() => setShowCleanup(false)}
        />
      )}
    </div>
  );
}
