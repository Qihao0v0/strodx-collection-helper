import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import "./ImportWizard.css";

interface ImportWizardProps {
  onImport: (inputPath: string, options: { stripPv: boolean; autoTag?: string; overwrite: boolean }) => void;
  onClose: () => void;
  existingTags: string[];
}

type Step = "select" | "preview" | "result";

export function ImportWizard({ onImport, onClose, existingTags }: ImportWizardProps) {
  const [step, setStep] = useState<Step>("select");
  const [inputPath, setInputPath] = useState("");
  const [stripPv, setStripPv] = useState(true);
  const [autoTag, setAutoTag] = useState("");
  const [overwrite, setOverwrite] = useState(false);
  const [result, setResult] = useState("");
  const [loading, setLoading] = useState(false);

  const handleNext = () => {
    if (step === "select" && inputPath.trim()) setStep("preview");
  };

  const chooseInputPath = async () => {
    try {
      const selected = await open({ directory: true, title: "Select level folder to import" });
      if (selected && typeof selected === "string") {
        setInputPath(selected);
      }
    } catch (e) {
      console.error("Failed to open import folder picker:", e);
      alert(`Failed to open directory picker: ${e}`);
    }
  };

  const handleImport = async () => {
    setLoading(true);
    try {
      onImport(inputPath, { stripPv, autoTag: autoTag || undefined, overwrite });
      setResult(`Import started for ${inputPath}`);
      setStep("result");
    } catch (e: any) {
      setResult(`Error: ${e.message || e}`);
      setStep("result");
    }
    setLoading(false);
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={e => e.stopPropagation()}>
        <h2>Import Level</h2>

        {step === "select" && (
          <div className="wizard-step">
            <label>Select folder to import (must contain maidata.txt):</label>
            <div className="path-picker">
              <span className="selected-path">{inputPath || "No folder selected"}</span>
              <button
                className="browse-btn"
                onClick={chooseInputPath}
              >
                Browse...
              </button>
            </div>
            <div className="wizard-actions">
              <button onClick={onClose}>Cancel</button>
              <button onClick={handleNext} disabled={!inputPath.trim()}>Next</button>
            </div>
          </div>
        )}

        {step === "preview" && (
          <div className="wizard-step">
            <p><strong>Source:</strong> {inputPath}</p>
            <div className="option-group">
              <label><input type="checkbox" checked={stripPv} onChange={e => setStripPv(e.target.checked)} /> Skip pv.mp4</label>
              <label><input type="checkbox" checked={overwrite} onChange={e => setOverwrite(e.target.checked)} /> Overwrite existing</label>
            </div>
            <div className="option-group">
              <label>Auto-tag:
                <select value={autoTag} onChange={e => setAutoTag(e.target.value)}>
                  <option value="">(none)</option>
                  {existingTags.map(t => <option key={t} value={t}>{t}</option>)}
                </select>
              </label>
            </div>
            <div className="wizard-actions">
              <button onClick={() => setStep("select")}>Back</button>
              <button onClick={handleImport} disabled={loading}>{loading ? "Importing..." : "Import"}</button>
            </div>
          </div>
        )}

        {step === "result" && (
          <div className="wizard-step">
            <p>{result}</p>
            <div className="wizard-actions">
              <button onClick={onClose}>Done</button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
