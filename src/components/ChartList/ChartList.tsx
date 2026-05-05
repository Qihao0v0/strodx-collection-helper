import { ChartCard, ChartCardProps } from "../ChartCard/ChartCard";
import "./ChartList.css";

interface ChartListProps {
  charts: ChartCardProps[];
  loading?: boolean;
  error?: string | null;
}

export function ChartList({ charts, loading, error }: ChartListProps) {
  if (loading) return <div className="chart-list-status">Loading...</div>;
  if (error) return <div className="chart-list-status error">Error: {error}</div>;
  if (charts.length === 0) return <div className="chart-list-status">No charts found.</div>;

  return (
    <div className="chart-grid">
      {charts.map(chart => (
        <ChartCard key={chart.levelId} {...chart} />
      ))}
    </div>
  );
}
