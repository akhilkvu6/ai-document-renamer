import { useState } from "react";
import type { AppSettings, OllamaStatus } from "../types/app";

interface SettingsModalProps {
  settings: AppSettings;
  ollamaStatus: OllamaStatus | null;
  onSave: (updated: AppSettings) => void;
  onRefreshOllama: () => void;
  onClose: () => void;
}

const SUPPORTED_TOKENS = [
  "{course_code}",
  "{module}",
  "{part}",
  "{title}",
  "{subject}",
  "{date}",
  "{doc_type}",
  "{institution}",
];

export function SettingsModal({
  settings,
  ollamaStatus,
  onSave,
  onRefreshOllama,
  onClose,
}: SettingsModalProps) {
  const [namingPattern, setNamingPattern] = useState(settings.namingPattern);
  const [ollamaEndpoint, setOllamaEndpoint] = useState(settings.ollamaEndpoint);
  const [ollamaModel, setOllamaModel] = useState(settings.ollamaModel);
  const [ocrLanguage, setOcrLanguage] = useState(settings.ocrLanguage);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onSave({
      ...settings,
      namingPattern:
        namingPattern.trim() || "{course_code} {module} {part} {title}",
      ollamaEndpoint: ollamaEndpoint.trim() || "http://127.0.0.1:11434",
      ollamaModel: ollamaModel.trim(),
      ocrLanguage: ocrLanguage.trim() || "eng",
    });
    onClose();
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-label="Application Settings">
      <form className="modal-card" onSubmit={handleSubmit}>
        <div className="panel-header viewer-header-row">
          <h2 className="panel-title">Settings (100% Local)</h2>
          <button type="button" className="btn btn-secondary btn-sm" onClick={onClose}>
            Close
          </button>
        </div>

        <div className="modal-body">
          <div className="field-card">
            <span className="field-label">Option 1 — Naming Pattern Template</span>
            <input
              type="text"
              className="text-input"
              value={namingPattern}
              onChange={(e) => setNamingPattern(e.target.value)}
            />
            <span className="field-hint-wrap">
              Supported tokens: {SUPPORTED_TOKENS.join(", ")}
            </span>
          </div>

          <div className="field-card">
            <div className="field-card-header">
              <span className="field-label">Local Ollama Endpoint</span>
              <button
                type="button"
                className="btn btn-secondary btn-sm"
                onClick={onRefreshOllama}
              >
                Check Ollama
              </button>
            </div>
            <input
              type="text"
              className="text-input"
              value={ollamaEndpoint}
              onChange={(e) => setOllamaEndpoint(e.target.value)}
            />
            {ollamaStatus && (
              <div
                className={
                  ollamaStatus.reachable ? "info-banner" : "warn-banner"
                }
              >
                {ollamaStatus.statusMessage}
              </div>
            )}
          </div>

          <div className="field-card">
            <span className="field-label">Local Ollama Model</span>
            {ollamaStatus && ollamaStatus.availableModels.length > 0 ? (
              <select
                className="text-input"
                value={ollamaModel}
                onChange={(e) => setOllamaModel(e.target.value)}
              >
                <option value="">-- Select installed model --</option>
                {ollamaStatus.availableModels.map((m) => (
                  <option key={m} value={m}>
                    {m}
                  </option>
                ))}
              </select>
            ) : (
              <input
                type="text"
                className="text-input"
                value={ollamaModel}
                onChange={(e) => setOllamaModel(e.target.value)}
                placeholder="e.g. qwen2.5:1.5b or qwen2.5:3b"
              />
            )}
          </div>

          <div className="field-card">
            <span className="field-label">Tesseract OCR Language</span>
            <input
              type="text"
              className="text-input"
              value={ocrLanguage}
              onChange={(e) => setOcrLanguage(e.target.value)}
              placeholder="eng (or eng+mal)"
            />
          </div>
        </div>

        <footer className="naming-footer">
          <button type="button" className="btn btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="btn btn-primary">
            Save Settings
          </button>
        </footer>
      </form>
    </div>
  );
}
