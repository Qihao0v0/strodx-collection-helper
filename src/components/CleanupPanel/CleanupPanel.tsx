import { useState } from "react";
import "./CleanupPanel.css";

interface PvFileInfo { level_id: string; size: number; }
interface CleanupReport { files_deleted: number; bytes_freed: number; }

interface CleanupPanelProps {
  onScan: () => Promise<PvFileInfo[]>;
  onDelete: () => Promise<CleanupReport>;
  onClose: () => void;
}

export function CleanupPanel({ onScan, onDelete, onClose }: CleanupPanelProps) {
  const [files, setFiles] = useState<PvFileInfo[] | null>(null);
  const [report, setReport] = useState<CleanupReport | null>(null);
  const [scanning, setScanning] = useState(false);
  const [deleting, setDeleting] = useState(false);

  const handleScan = async () => {
    setScanning(true);
    try { setFiles(await onScan()); } catch (e: any) { alert(e.message); }
    setScanning(false);
  };

  const handleDelete = async () => {
    if (!confirm(`Delete ${files?.length || 0} pv.mp4 files? This cannot be undone.`)) return;
    setDeleting(true);
    try { setReport(await onDelete()); setFiles([]); } catch (e: any) { alert(e.message); }
    setDeleting(false);
  };

  const totalSize = files?.reduce((s, f) => s + f.size, 0) || 0;

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={e => e.stopPropagation()}>
        <h2>pv.mp4 Cleanup</h2>

        {files === null && (
          <div className="cleanup-step">
            <p>Scan for pv.mp4 files in all level folders.</p>
            <button className="scan-btn" onClick={handleScan} disabled={scanning}>
              {scanning ? "Scanning..." : "Scan"}
            </button>
            <button className="cancel-btn" onClick={onClose}>Close</button>
          </div>
        )}

        {files !== null && files.length === 0 && (
          <div className="cleanup-step">
            <p>No pv.mp4 files found.</p>
            <button onClick={onClose}>Close</button>
          </div>
        )}

        {files !== null && files.length > 0 && (
          <div className="cleanup-step">
            <p>Found {files.length} pv.mp4 files ({(totalSize / 1024 / 1024).toFixed(1)} MB)</p>
            <ul className="file-list">
              {files.map(f => <li key={f.level_id}>{f.level_id} — {(f.size / 1024).toFixed(1)} KB</li>)}
            </ul>
            <button className="delete-btn" onClick={handleDelete} disabled={deleting}>
              {deleting ? "Deleting..." : `Delete All (${(totalSize / 1024 / 1024).toFixed(1)} MB)`}
            </button>
            <button className="cancel-btn" onClick={onClose}>Close</button>
          </div>
        )}

        {report && (
          <div className="report">
            Deleted {report.files_deleted} files, freed {(report.bytes_freed / 1024 / 1024).toFixed(1)} MB.
          </div>
        )}
      </div>
    </div>
  );
}
