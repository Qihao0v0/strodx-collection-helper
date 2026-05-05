import { BrowserRouter, Routes, Route, useParams } from "react-router-dom";
import { QueryClient, QueryClientProvider, useQuery, useQueryClient } from "@tanstack/react-query";
import { DataProvider, useDataDir } from "./contexts/DataContext";
import { Layout } from "./components/Layout/Layout";
import { ChartDetail } from "./components/ChartDetail/ChartDetail";
import { fetchChartDetail } from "./hooks/useCharts";
import {
  createCollection,
  getCollectionSongs,
  tagSong,
  untagSong,
  useCollections,
} from "./hooks/useCollections";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: false,
      staleTime: 30_000,
    },
  },
});

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <DataProvider>
        <BrowserRouter>
          <Routes>
            <Route path="/" element={<Layout />}>
              <Route index element={null} />
              <Route path="song/:levelId" element={<ChartDetailWrapper />} />
            </Route>
          </Routes>
        </BrowserRouter>
      </DataProvider>
    </QueryClientProvider>
  );
}

function ChartDetailWrapper() {
  const { levelId = "" } = useParams<{ levelId: string }>();
  const decodedLevelId = levelId;
  const { dataDir } = useDataDir();
  const queryClient = useQueryClient();
  const { data: collections = [] } = useCollections();

  const detailQuery = useQuery({
    queryKey: ["chart-detail", dataDir, decodedLevelId],
    queryFn: () => fetchChartDetail(dataDir, decodedLevelId),
    enabled: Boolean(dataDir && decodedLevelId),
  });

  const tagsQuery = useQuery({
    queryKey: ["chart-tags", dataDir, decodedLevelId, collections.map(c => c.name).join("\u0000")],
    queryFn: async () => {
      const entries = await Promise.all(
        collections.map(async c => [c.name, await getCollectionSongs(dataDir, c.name)] as const),
      );
      return entries
        .filter(([, songs]) => songs.includes(decodedLevelId))
        .map(([name]) => name);
    },
    enabled: Boolean(dataDir && decodedLevelId && collections.length),
  });

  const refreshTags = () => {
    queryClient.invalidateQueries({ queryKey: ["collections", dataDir] });
    queryClient.invalidateQueries({ queryKey: ["chart-tags", dataDir, decodedLevelId] });
    queryClient.invalidateQueries({ queryKey: ["collection-songs", dataDir] });
  };

  const handleAddTag = async (tagName: string) => {
    try {
      await createCollection(dataDir, tagName);
    } catch (e) {
      if (!String(e).toLowerCase().includes("already exists")) {
        console.error("Failed to create tag:", e);
        alert(`Failed to create tag: ${e}`);
        return;
      }
    }

    try {
      await tagSong(dataDir, decodedLevelId, tagName);
      refreshTags();
    } catch (e) {
      console.error("Failed to tag chart:", e);
      alert(`Failed to tag chart: ${e}`);
    }
  };

  const handleRemoveTag = async (tagName: string) => {
    try {
      await untagSong(dataDir, decodedLevelId, tagName);
      refreshTags();
    } catch (e) {
      console.error("Failed to remove tag:", e);
      alert(`Failed to remove tag: ${e}`);
    }
  };

  const chart = detailQuery.data
    ? {
        levelId: detailQuery.data.level_id,
        title: detailQuery.data.title,
        artist: detailQuery.data.artist,
        bpm: detailQuery.data.whole_bpm ?? undefined,
        difficulties: detailQuery.data.difficulties,
        charters: detailQuery.data.charters,
        tags: tagsQuery.data ?? [],
      }
    : null;

  return (
    <ChartDetail
      chart={chart}
      loading={detailQuery.isLoading || tagsQuery.isLoading}
      error={detailQuery.error?.message || tagsQuery.error?.message || null}
      onAddTag={handleAddTag}
      onRemoveTag={handleRemoveTag}
    />
  );
}

export default App;
