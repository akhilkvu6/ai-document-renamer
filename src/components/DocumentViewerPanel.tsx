import type { ExtractedDocument, QueueItem, QueuePhase } from "../types/app";
import { DocumentRenderer } from "./viewers/DocumentRenderer";

const SUPPORTED_FORMATS = [
  "PDF (Text & Scanned OCR)",
  "XLS / XLSX",
  "DOC / DOCX",
  "PPT / PPTX",
  "TXT",
  "CSV",
  "RTF",
];

interface DocumentViewerPanelProps {
  phase: QueuePhase;
  currentItem: QueueItem | null;
  extracted: ExtractedDocument | null;
  extractionError: string | null;
  isOcrRunning: boolean;
  onRunOcr: (pagesBase64Png: string[]) => void;
  renamedCount: number;
  skippedCount: number;
}

export function DocumentViewerPanel({
  phase,
  currentItem,
  extracted,
  extractionError,
  isOcrRunning,
  onRunOcr,
  renamedCount,
  skippedCount,
}: DocumentViewerPanelProps) {
  return (
    <section className="panel viewer-panel" aria-label="Document Viewer">
      <div className="panel-header viewer-header-row">
        <div>
          <h2 className="panel-title">Document Viewer</h2>
          <p className="panel-subtitle">
            {currentItem
              ? `${currentItem.document.fileName} — ${currentItem.document.directory}`
              : "In-app document preview workspace (no external applications required)"}
          </p>
        </div>
        {extracted && (
          <div className="viewer-header-badges">
            <span className="status-pill">
              {extracted.pageOrSheetCount} page(s)/sheet(s)
            </span>
            <span className="status-pill">
              {extracted.fullTextCharCount.toLocaleString()} chars extracted
            </span>
            {extracted.needsOcr && !extracted.ocrApplied && (
              <span className="status-pill status-warn">Scanned PDF (OCR needed)</span>
            )}
            {extracted.ocrApplied && (
              <span className="status-pill status-ok">OCR Merged</span>
            )}
          </div>
        )}
      </div>

      {phase === "queueComplete" ? (
        <div className="viewer-empty-state">
          <div className="empty-card">
            <h3>Queue Complete</h3>
            <p>
              All selected documents have been reviewed sequentially:{" "}
              <strong>{renamedCount}</strong> renamed,{" "}
              <strong>{skippedCount}</strong> skipped.
            </p>
          </div>
        </div>
      ) : currentItem ? (
        <div className="viewer-active-body">
          {extractionError && (
            <div className="warn-banner">
              Content extraction warning: {extractionError}
            </div>
          )}
          {currentItem.exactDuplicateGroupId !== null && (
            <div className="warn-banner">
              Exact Duplicate Group #{currentItem.exactDuplicateGroupId} (SHA-256
              match). Use &ldquo;Compare Duplicates&rdquo; in the top bar to
              review side-by-side.
            </div>
          )}
          <div className="viewer-render-area">
            <DocumentRenderer
              filePath={currentItem.document.fullPath}
              needsOcr={Boolean(extracted?.needsOcr)}
              onRunOcr={onRunOcr}
              isOcrRunning={isOcrRunning}
            />
          </div>
        </div>
      ) : (
        <div className="viewer-empty-state">
          <div className="empty-card">
            <h3>No document loaded</h3>
            <p>
              Select a file, multiple files, or a folder to begin sequential
              review. Each document is displayed here before any rename decision.
            </p>
            <div className="format-list" aria-label="Supported formats">
              {SUPPORTED_FORMATS.map((fmt) => (
                <span key={fmt} className="format-chip">
                  {fmt}
                </span>
              ))}
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
