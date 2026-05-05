import { useNavigate } from "react-router-dom";
import "./ChartCard.css";

export interface ChartCardProps {
  levelId: string;
  title: string;
  artist: string;
  difficulties: Record<string, string>;
  tags: string[];
  onClick?: (levelId: string) => void;
  quickTagName?: string | null;
}

export function ChartCard({ levelId, artist, difficulties, tags, onClick, quickTagName }: ChartCardProps) {
  const navigate = useNavigate();
  const handleOpen = () => {
    if (onClick) {
      onClick(levelId);
      return;
    }
    navigate(`/song/${encodeURIComponent(levelId)}`);
  };
  const diffs = Object.entries(difficulties)
    .map(([k, v]) => `${k}=${v}`)
    .join(" | ");

  return (
    <div
      className={`chart-card ${quickTagName ? "quick-tagging" : ""} ${quickTagName && tags.includes(quickTagName) ? "quick-tagged" : ""}`}
      onClick={handleOpen}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => { if (e.key === "Enter") handleOpen(); }}
    >
      <h3 className="chart-card-title">{levelId}</h3>
      <p className="chart-card-artist">{artist}</p>
      <p className="chart-card-diffs">{diffs}</p>
      {tags.length > 0 && (
        <div className="chart-card-tags">
          {tags.map(tag => <span key={tag} className="tag-badge">{tag}</span>)}
        </div>
      )}
    </div>
  );
}
