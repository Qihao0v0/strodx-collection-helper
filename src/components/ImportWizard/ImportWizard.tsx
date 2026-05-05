import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import "./ImportWizard.css";

interface ImportWizardProps {
  onImport: (inputPaths: string[], options: { stripPv: boolean; autoTags: string[]; overwrite: boolean }) => Promise<string> | string;
  onClose: () => void;
  existingTags: string[];
}

type Step = "select" | "preview" | "result";

export function ImportWizard({ onImport, onClose, existingTags }: ImportWizardProps) {
  const [step, setStep] = useState<Step>("select");
  const [inputPaths, setInputPaths] = useState<string[]>([]);
  const [stripPv, setStripPv] = useState(true);
  const [selectedTags, setSelectedTags] = useState<string[]>([]);
  const [newTags, setNewTags] = useState("");
  const [overwrite, setOverwrite] = useState(false);
  const [result, setResult] = useState("");
  const [loading, setLoading] = useState(false);

  const handleNext = () => {
    if (step === "select" && inputPaths.length > 0) setStep("preview");
  };

  const chooseFolder = async () => {
    try {
      const selected = await open({ directory: true, title: "Select level folder to import" });
      if (selected && typeof selected === "string") {
        setInputPaths([selected]);
      }
    } catch (e) {
      console.error("Failed to open import folder picker:", e);
      alert(`Failed to open directory picker: ${e}`);
    }
  };

  const chooseFiles = async () => {
    try {
      const selected = await open({
        multiple: true,
        title: "Select .adx or .zip packages to import",
        filters: [{ name: "AstroDX packages", extensions: ["adx", "zip"] }],
      });
      if (Array.isArray(selected)) {
        setInputPaths(selected);
      } else if (selected && typeof selected === "string") {
        setInputPaths([selected]);
      }
    } catch (e) {
      console.error("Failed to open import file picker:", e);
      alert(`Failed to open file picker: ${e}`);
    }
  };

  const toggleTag = (tag: string) => {
    setSelectedTags(current =>
      current.includes(tag) ? current.filter(t => t !== tag) : [...current, tag],
    );
  };

  const autoTags = [
    ...selectedTags,
    ...newTags
      .split(",")
      .map(t => t.trim())
      .filter(Boolean),
  ].filter((tag, index, tags) => tags.indexOf(tag) === index);

  const handleImport = async () => {
    setLoading(true);
    try {
      const message = await onImport(inputPaths, { stripPv, autoTags, overwrite });
      setResult(message);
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
        <h2>Import Levels</h2>

        {step === "select" && (
          <div className="wizard-step">
            <label>Select a level folder, or select one or more .adx/.zip packages:</label>
            <div className="path-picker import-picker-actions">
              <button className="browse-btn" onClick={chooseFolder}>Choose Folder</button>
              <button className="browse-btn" onClick={chooseFiles}>Choose .adx / .zip Files</button>
            </div>
            <div className="selected-path import-selection">
              {inputPaths.length === 0 ? (
                "No input selected"
              ) : (
                inputPaths.map(path => <div key={path}>{path}</div>)
              )}
            </div>
            <div className="wizard-actions">
              <button onClick={onClose}>Cancel</button>
              <button onClick={handleNext} disabled={inputPaths.length === 0}>Next</button>
            </div>
          </div>
        )}

        {step === "preview" && (
          <div className="wizard-step">
            <p><strong>Sources:</strong> {inputPaths.length} item(s)</p>
            <div className="option-group">
              <label><input type="checkbox" checked={stripPv} onChange={e => setStripPv(e.target.checked)} /> Skip pv.mp4</label>
              <label><input type="checkbox" checked={overwrite} onChange={e => setOverwrite(e.target.checked)} /> Overwrite existing</label>
            </div>
            <div className="option-group">
              <label>Apply existing tags:</label>
              <div className="tag-checkboxes">
                {existingTags.length === 0 && <span className="muted">No existing tags</span>}
                {existingTags.map(tag => (
                  <label key={tag}>
                    <input
                      type="checkbox"
                      checked={selectedTags.includes(tag)}
                      onChange={() => toggleTag(tag)}
                    />
                    {tag}
                  </label>
                ))}
              </div>
            </div>
            <div className="option-group">
              <label>New tags for this batch:</label>
              <input
                className="new-tags-input"
                value={newTags}
                onChange={e => setNewTags(e.target.value)}
                placeholder="Comma-separated, e.g. Favorites, To Review"
              />
            </div>
            <div className="wizard-actions">
              <button onClick={() => setStep("select")}>Back</button>
              <button onClick={handleImport} disabled={loading}>{loading ? "Importing..." : "Import"}</button>
            </div>
          </div>
        )}

        {step === "result" && (
          <div className="wizard-step">
            <pre className="import-result">{result}</pre>
            <div className="wizard-actions">
              <button onClick={onClose}>Done</button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
