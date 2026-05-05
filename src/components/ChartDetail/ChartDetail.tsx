import { useParams, useNavigate } from "react-router-dom";
import "./ChartDetail.css";

export interface ChartDetailData {
  levelId: string;
  title: string;
  artist: string;
  bpm?: number;
  difficulties: Record<string, string>;
  charters: Record<string, string>;
  tags: string[];
}

interface ChartDetailProps {
  chart: ChartDetailData | null;
  loading?: boolean;
  error?: string | null;
  onAddTag: (tagName: string) => void;
  onRemoveTag: (tagName: string) => void;
}

export function ChartDetail({ chart, loading, error, onAddTag, onRemoveTag }: ChartDetailProps) {
  const { levelId } = useParams<{ levelId: string }>();
  const navigate = useNavigate();

  if (loading) return <div className="detail-status">Loading...</div>;
  if (error) return <div className="detail-status error">Error: {error}</div>;
  if (!chart) return <div className="detail-status">Chart "{levelId}" not found.</div>;

  const diffKeys = Object.keys(chart.difficulties).sort();
  const diffLabels: Record<string, string> = {
    Lv1: "BAS",
    Lv2: "ADV",
    Lv3: "EXP",
    Lv4: "MAS",
    Lv5: "REM",
    Lv6: "RM2",
    Lv7: "DX",
  };

  return (
    <div className="chart-detail">
      <button className="back-btn" onClick={() => navigate("/")}>Back</button>
      <h1 className="detail-title">{chart.levelId}</h1>
      <p className="detail-artist">{chart.artist}</p>
      {chart.bpm && <p className="detail-bpm">BPM: {chart.bpm}</p>}

      <h3>Difficulties</h3>
      <table className="difficulty-table">
        <thead>
          <tr>
            <th>Level</th>
            <th>Rating</th>
            <th>Charter</th>
          </tr>
        </thead>
        <tbody>
          {diffKeys.map(key => (
            <tr key={key}>
              <td>{diffLabels[key] || key}</td>
              <td>{chart.difficulties[key]}</td>
              <td>{chart.charters[key] || "-"}</td>
            </tr>
          ))}
        </tbody>
      </table>

      <h3>Tags</h3>
      <div className="detail-tags">
        {chart.tags.length === 0 && <span className="detail-empty">No tags yet.</span>}
        {chart.tags.map(tag => (
          <span key={tag} className="detail-tag">
            {tag}
            <button onClick={() => onRemoveTag(tag)} title="Remove tag">x</button>
          </span>
        ))}
      </div>
      <div className="add-tag">
        <input id="add-tag-input" placeholder="Add tag..." />
        <button onClick={() => {
          const input = document.getElementById("add-tag-input") as HTMLInputElement;
          if (input.value.trim()) {
            onAddTag(input.value.trim());
            input.value = "";
          }
        }}>Add</button>
      </div>
    </div>
  );
}
