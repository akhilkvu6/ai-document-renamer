import { useEffect, useState } from "react";
import { validateDestinationFilename } from "../services/backend";
import type {
  AiFilenamePrediction,
  AppSettings,
  FilenameOptionKind,
  PatternSuggestion,
  QueueItem,
  ValidationResult,
} from "../types/app";

interface FilenamePanelProps {
  settings: AppSettings;
  currentItem: QueueItem | null;
  patternSuggestion: PatternSuggestion | null;
  aiPrediction: AiFilenamePrediction | null;
  aiLoading: boolean;
  aiError: string | null;
  notice: string | null;
  errorBanner: string | null;
  isBusy: boolean;
  onRetryAi: () => void;
  onApproveAndRename: (proposedStem: string) => void;
  onDiscardAndSkip: () => void;
}

export function FilenamePanel({
  settings,
  currentItem,
  patternSuggestion,
  aiPrediction,
  aiLoading,
  aiError,
  notice,
  errorBanner,
  isBusy,
  onRetryAi,
  onApproveAndRename,
  onDiscardAndSkip,
}: FilenamePanelProps) {
  const [selectedOption, setSelectedOption] =
    useState<FilenameOptionKind>("pattern");
  const [patternValue, setPatternValue] = useState("");
  const [aiValue, setAiValue] = useState("");
  const [customValue, setCustomValue] = useState("");
  const [validation, setValidation] = useState<ValidationResult | null>(null);

  useEffect(() => {
    setPatternValue("");
    setAiValue("");
    setCustomValue("");
    setSelectedOption("pattern");
    setValidation(null);
  }, [currentItem?.document.fullPath]);

  useEffect(() => {
    if (patternSuggestion) {
      setPatternValue(patternSuggestion.stem);
    }
  }, [patternSuggestion]);

  useEffect(() => {
    if (aiPrediction) {
      setAiValue(aiPrediction.suggestedStem);
    }
  }, [aiPrediction]);

  const activeStem =
    selectedOption === "pattern"
      ? patternValue
      : selectedOption === "ai"
      ? aiValue
      : customValue;

  useEffect(() => {
    if (!currentItem || !activeStem.trim()) {
      setValidation(null);
      return;
    }
    let cancelled = false;
    validateDestinationFilename(currentItem.document.fullPath, activeStem)
      .then((res) => {
        if (!cancelled) setValidation(res);
      })
      .catch(() => {
        if (!cancelled) setValidation(null);
      });
    return () => {
      cancelled = true;
    };
  }, [currentItem, activeStem]);

  const canApprove =
    Boolean(currentItem) &&
    !isBusy &&
    Boolean(activeStem.trim()) &&
    validation !== null &&
    validation.isValid;

  return (
    <section className="panel naming-panel" aria-label="Filename Generation">
      <div className="panel-header">
        <div>
          <h2 className="panel-title">Filename Generation</h2>
          <p className="panel-subtitle">
            Review, edit, and explicitly approve each rename individually
          </p>
        </div>
      </div>

      <div className="naming-body">
        {notice && (
          <div className="info-banner" role="status">
            {notice}
          </div>
        )}

        {errorBanner && (
          <div className="error-banner" role="alert">
            {errorBanner}
          </div>
        )}

        <div className="field-card">
          <div className="field-card-header">
            <span className="field-label">A. Existing Filename</span>
            {currentItem && (
              <span className="field-hint">
                .{currentItem.document.extension} preserved
              </span>
            )}
          </div>
          <div className="readonly-filename">
            {currentItem
              ? currentItem.document.fileName
              : "No active document in queue"}
          </div>
        </div>

        <label
          className={`field-card option-card ${
            selectedOption === "pattern" ? "option-selected" : ""
          }`}
        >
          <div className="field-card-header">
            <span className="option-title">
              <input
                type="radio"
                name="filenameOption"
                checked={selectedOption === "pattern"}
                onChange={() => setSelectedOption("pattern")}
                disabled={!currentItem}
              />
              B. Option 1 — Pattern-Based
            </span>
            <span className="field-hint">{settings.namingPattern}</span>
          </div>
          <input
            type="text"
            className="text-input"
            value={patternValue}
            onChange={(e) => {
              setSelectedOption("pattern");
              setPatternValue(e.target.value);
            }}
            placeholder="Generated from independent pattern engine..."
            disabled={!currentItem}
          />
        </label>

        <label
          className={`field-card option-card ${
            selectedOption === "ai" ? "option-selected" : ""
          }`}
        >
          <div className="field-card-header">
            <span className="option-title">
              <input
                type="radio"
                name="filenameOption"
                checked={selectedOption === "ai"}
                onChange={() => setSelectedOption("ai")}
                disabled={!currentItem}
              />
              C. Option 2 — AI-Predicted
            </span>
            <div className="toolbar-group">
              {aiPrediction && (
                <span
                  className={`status-pill ${
                    aiPrediction.confidence === "low"
                      ? "status-warn"
                      : "status-ok"
                  }`}
                >
                  {aiPrediction.confidence} confidence
                </span>
              )}
              {currentItem && (
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  disabled={aiLoading}
                  onClick={(e) => {
                    e.preventDefault();
                    onRetryAi();
                  }}
                >
                  {aiLoading ? "Analyzing..." : "Run AI"}
                </button>
              )}
            </div>
          </div>
          <input
            type="text"
            className="text-input"
            value={aiValue}
            onChange={(e) => {
              setSelectedOption("ai");
              setAiValue(e.target.value);
            }}
            placeholder={
              aiLoading
                ? "Analyzing extracted content with local Ollama..."
                : "Predicted from extracted document contents..."
            }
            disabled={!currentItem}
          />
          {aiPrediction && (
            <div className="ai-meta-note">
              {aiPrediction.explanation}
              {aiPrediction.uncertaintyNotes && (
                <div className="warn-banner">{aiPrediction.uncertaintyNotes}</div>
              )}
            </div>
          )}
          {aiError && <div className="warn-banner">{aiError}</div>}
        </label>

        <label
          className={`field-card option-card ${
            selectedOption === "custom" ? "option-selected" : ""
          }`}
        >
          <div className="field-card-header">
            <span className="option-title">
              <input
                type="radio"
                name="filenameOption"
                checked={selectedOption === "custom"}
                onChange={() => setSelectedOption("custom")}
                disabled={!currentItem}
              />
              D. Option 3 — Custom
            </span>
            <span className="field-hint">Never overwritten</span>
          </div>
          <input
            type="text"
            className="text-input"
            value={customValue}
            onChange={(e) => {
              setSelectedOption("custom");
              setCustomValue(e.target.value);
            }}
            placeholder="Enter custom filename (without extension)..."
            disabled={!currentItem}
          />
        </label>

        {validation && currentItem && (
          <div className="validation-box">
            <div className="validation-preview">
              Destination: <strong>{validation.normalizedFileName}</strong>
            </div>
            {validation.errors.map((err) => (
              <div key={err} className="error-banner" role="alert">
                {err}
              </div>
            ))}
            {validation.warnings.map((warn) => (
              <div key={warn} className="warn-banner">
                {warn}
              </div>
            ))}
          </div>
        )}
      </div>

      <footer className="naming-footer">
        <button
          type="button"
          className="btn btn-secondary"
          disabled={!currentItem || isBusy}
          onClick={onDiscardAndSkip}
        >
          Discard &amp; Skip
        </button>
        <button
          type="button"
          className="btn btn-primary"
          disabled={!canApprove}
          onClick={() => onApproveAndRename(activeStem)}
        >
          Approve &amp; Rename
        </button>
      </footer>
    </section>
  );
}
