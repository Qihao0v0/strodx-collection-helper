import { useQuery } from "@tanstack/react-query";
import { useDataDir } from "../contexts/DataContext";
import { invoke } from "@tauri-apps/api/core";

export interface ChartSummary {
  level_id: string;
  title: string;
  artist: string;
  whole_bpm: number | null;
  difficulties: Record<string, string>;
  charters: Record<string, string>;
  extra: Record<string, string>;
}

async function fetchCharts(dataDir: string): Promise<ChartSummary[]> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("get_charts");
}

export function useCharts() {
  const { dataDir } = useDataDir();
  return useQuery({
    queryKey: ["charts", dataDir],
    queryFn: () => fetchCharts(dataDir),
    enabled: Boolean(dataDir),
  });
}

export async function fetchChartDetail(dataDir: string, levelId: string): Promise<ChartSummary> {
  await invoke("set_data_dir", { path: dataDir });
  return invoke("get_chart_detail", { levelId });
}
