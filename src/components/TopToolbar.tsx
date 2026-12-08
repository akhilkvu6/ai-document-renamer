import type { AppSettings, OllamaStatus, QueueSnapshot } from "../types/app";

interface TopToolbarProps {
  queue: QueueSnapshot;
  similarPairsCount: number;
  sqliteReady: boolean;
  ollamaStatus: OllamaStatus | null;
  settings: AppSettings;
  isBusy: boolean;
  onSelectSingleFile: () => void;
  onSelectMultipleFiles: () => void;
  onSelectFolder: () => void;
  onOpenDuplicateComparison: () => void;
  onOpenSettings: () => void;
}

export function TopToolbar({
  queue,
  similarPairsCount,
  sqliteReady,
  ollamaStatus,
  settings,
  isBusy,
  onSelectSingleFile,
  onSelectMultipleFiles,
  onSelectFolder,
  onOpenDuplicateComparison,
  onOpenSettings,
}: TopToolbarProps) {
  const queueLabel =
    queue.totalCount === 0
      ? "Queue: 0 / 0"
      : queue.phase === "queueComplete"
      ? `Queue Complete (${queue.renamedCount} renamed, ${queue.skippedCount} skipped)`
      : `Document ${(queue.currentIndex ?? 0) + 1} of ${queue.totalCount}`;

  const totalDuplicateGroups =
    queue.exactDuplicateGroups.length + similarPairsCount;

  const ollamaReady = Boolean(
    ollamaStatus?.reachable && ollamaStatus?.configuredModelAvailable
  );

  return (
    <header className="top-toolbar">
      <div className="toolbar-group">
        <span className="app-brand">AI Document Renamer</span>
        <div className="toolbar-actions">
          <button
            type="button"
            className="btn btn-secondary"
            disabled={isBusy}
            onClick={onSelectSingleFile}
          >
            Select File
          </button>
          <button
            type="button"
            className="btn btn-secondary"
            disabled={isBusy}
            onClick={onSelectMultipleFiles}
          >
            Select Files
          </button>
          <button
            type="button"
            className="btn btn-secondary"
            disabled={isBusy}
            onClick={onSelectFolder}
          >
            Select Folder
          </button>
          {totalDuplicateGroups > 0 && (
            <button
              type="button"
              className="btn btn-secondary"
              disabled={isBusy}
              onClick={onOpenDuplicateComparison}
            >
              Compare Duplicates ({totalDuplicateGroups})
            </button>
          )}
        </div>
      </div>

      <div className="toolbar-group toolbar-status">
        {queue.exactDuplicateGroups.length > 0 && (
          <span className="status-pill status-warn">
            Exact: {queue.exactDuplicateGroups.length}
          </span>
        )}
        {similarPairsCount > 0 && (
          <span className="status-pill status-ok">
            Similar: {similarPairsCount}
          </span>
        )}
        <span className="status-pill">{queueLabel}</span>
        <span
          className={`status-pill ${ollamaReady ? "status-ok" : "status-warn"}`}
          title={ollamaStatus?.statusMessage ?? "Local Ollama status"}
        >
          {ollamaReady
            ? `Ollama: ${settings.ollamaModel}`
            : ollamaStatus?.reachable
            ? "Ollama: Select Model"
            : "Ollama: Offline"}
        </span>
        <span
          className={`status-pill ${sqliteReady ? "status-ok" : "status-muted"}`}
          title={`OCR: ${settings.ocrLanguage} | Pattern: ${settings.namingPattern}`}
        >
          {sqliteReady ? "SQLite Ready" : "UI Shell Mode"}
        </span>
        <button
          type="button"
          className="btn btn-secondary btn-sm"
          onClick={onOpenSettings}
        >
          Settings
        </button>
      </div>
    </header>
  );
}
