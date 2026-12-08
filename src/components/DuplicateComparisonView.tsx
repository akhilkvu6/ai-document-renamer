import { useEffect, useState } from "react";
import {
  extractDocumentContent,
  recommendDuplicatePreference,
  runOcrOnPages,
} from "../services/backend";
import type {
  AiDuplicateRecommendation,
  ContentSimilarPair,
  DuplicateDecision,
  ExactDuplicateGroup,
  ExtractedDocument,
  QueueItem,
} from "../types/app";
import { DocumentRenderer } from "./viewers/DocumentRenderer";

interface ComparisonPair {
  pairId: string;
  label: string;
  isExact: boolean;
  itemA: QueueItem;
  itemB: QueueItem;
  decision?: DuplicateDecision | null;
}

interface PaneOcrState {
  extracted: ExtractedDocument | null;
  isOcrRunning: boolean;
  ocrError: string | null;
}

const EMPTY_PANE_OCR: PaneOcrState = {
  extracted: null,
  isOcrRunning: false,
  ocrError: null,
};

interface DuplicateComparisonViewProps {
  itemsByIndex: Map<number, QueueItem>;
  exactGroups: ExactDuplicateGroup[];
  similarPairs: ContentSimilarPair[];
  ocrLanguage: string;
  onRecordDecision: (pairId: string, decision: DuplicateDecision) => void;
  onOcrUpdated: () => void;
  onClose: () => void;
}

export function DuplicateComparisonView({
  itemsByIndex,
  exactGroups,
  similarPairs,
  ocrLanguage,
  onRecordDecision,
  onOcrUpdated,
  onClose,
}: DuplicateComparisonViewProps) {
  const pairs: ComparisonPair[] = [];

  for (const grp of exactGroups) {
    for (let i = 0; i + 1 < grp.itemIndices.length; i++) {
      const itemA = itemsByIndex.get(grp.itemIndices[i]);
      const itemB = itemsByIndex.get(grp.itemIndices[i + 1]);
      if (itemA && itemB) {
        pairs.push({
          pairId: `exact-${grp.groupId}-${i}`,
          label: `Exact Duplicate (SHA-256 identical)`,
          isExact: true,
          itemA,
          itemB,
        });
      }
    }
  }

  for (const sim of similarPairs) {
    const itemA = itemsByIndex.get(sim.indexA);
    const itemB = itemsByIndex.get(sim.indexB);
    if (itemA && itemB) {
      pairs.push({
        pairId: sim.pairId,
        label: `Content Similar (${Math.round(sim.similarityScore * 100)}% overlap)`,
        isExact: false,
        itemA,
        itemB,
        decision: sim.decision,
      });
    }
  }

  const [pairIdx, setPairIdx] = useState(0);
  const [localDecisions, setLocalDecisions] = useState<
    Record<string, DuplicateDecision>
  >({});
  const [paneA, setPaneA] = useState<PaneOcrState>(EMPTY_PANE_OCR);
  const [paneB, setPaneB] = useState<PaneOcrState>(EMPTY_PANE_OCR);
  const [aiRec, setAiRec] = useState<AiDuplicateRecommendation | null>(null);
  const [aiRecLoading, setAiRecLoading] = useState(false);
  const [aiRecError, setAiRecError] = useState<string | null>(null);

  const active = pairs[pairIdx];
  const pathA = active?.itemA.document.fullPath ?? null;
  const pathB = active?.itemB.document.fullPath ?? null;

  useEffect(() => {
    setAiRec(null);
    setAiRecError(null);
  }, [active?.pairId]);

  useEffect(() => {
    setPaneA(EMPTY_PANE_OCR);
    if (!pathA) return;
    let cancelled = false;
    extractDocumentContent(pathA)
      .then((doc) => {
        if (!cancelled)
          setPaneA({ extracted: doc, isOcrRunning: false, ocrError: null });
      })
      .catch(() => {
        // Viewer still renders even if extraction fails
      });
    return () => {
      cancelled = true;
    };
  }, [pathA]);

  useEffect(() => {
    setPaneB(EMPTY_PANE_OCR);
    if (!pathB) return;
    let cancelled = false;
    extractDocumentContent(pathB)
      .then((doc) => {
        if (!cancelled)
          setPaneB({ extracted: doc, isOcrRunning: false, ocrError: null });
      })
      .catch(() => {
        // Viewer still renders even if extraction fails
      });
    return () => {
      cancelled = true;
    };
  }, [pathB]);

  const handlePaneOcr = async (
    targetPath: string,
    pagesBase64Png: string[],
    setPane: React.Dispatch<React.SetStateAction<PaneOcrState>>
  ) => {
    setPane((prev) => ({ ...prev, isOcrRunning: true, ocrError: null }));
    try {
      const updatedDoc = await runOcrOnPages(
        targetPath,
        pagesBase64Png,
        ocrLanguage
      );
      setPane({ extracted: updatedDoc, isOcrRunning: false, ocrError: null });
      onOcrUpdated();
    } catch (err) {
      setPane((prev) => ({
        ...prev,
        isOcrRunning: false,
        ocrError: err instanceof Error ? err.message : String(err),
      }));
    }
  };

  const handleRequestAdvisory = async () => {
    if (!active) return;
    setAiRecLoading(true);
    setAiRecError(null);
    try {
      const rec = await recommendDuplicatePreference({
        isExactDuplicate: active.isExact,
        fileAName: active.itemA.document.fileName,
        fileADir: active.itemA.document.directory,
        fileAOcrApplied: Boolean(paneA.extracted?.ocrApplied),
        fileACharCount: paneA.extracted?.fullTextCharCount ?? 0,
        fileASample: paneA.extracted?.sampledText.slice(0, 3000) ?? "",
        fileBName: active.itemB.document.fileName,
        fileBDir: active.itemB.document.directory,
        fileBOcrApplied: Boolean(paneB.extracted?.ocrApplied),
        fileBCharCount: paneB.extracted?.fullTextCharCount ?? 0,
        fileBSample: paneB.extracted?.sampledText.slice(0, 3000) ?? "",
      });
      setAiRec(rec);
    } catch (err) {
      setAiRecError(err instanceof Error ? err.message : String(err));
    } finally {
      setAiRecLoading(false);
    }
  };

  if (!active) {
    return (
      <div className="comparison-overlay">
        <div className="comparison-header">
          <strong>Duplicate Comparison</strong>
          <button type="button" className="btn btn-secondary" onClick={onClose}>
            Back to Rename Queue
          </button>
        </div>
        <div className="viewer-empty-state">
          <div className="empty-card">
            <h3>No duplicate or content-similar pairs detected</h3>
            <p>All documents in the current queue appear distinct.</p>
          </div>
        </div>
      </div>
    );
  }

  const currentDecision =
    localDecisions[active.pairId] ?? active.decision ?? null;

  const choose = (decision: DuplicateDecision) => {
    setLocalDecisions((prev) => ({ ...prev, [active.pairId]: decision }));
    onRecordDecision(active.pairId, decision);
  };

  return (
    <div
      className="comparison-overlay"
      role="dialog"
      aria-label="Side-by-Side Duplicate Comparison"
    >
      <header className="comparison-header">
        <div className="toolbar-group">
          <strong>Duplicate Comparison</strong>
          <span
            className={`status-pill ${active.isExact ? "status-warn" : "status-ok"}`}
          >
            {active.label}
          </span>
          <span className="status-pill">
            Pair {pairIdx + 1} of {pairs.length}
          </span>
        </div>

        <div className="toolbar-group">
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            disabled={aiRecLoading}
            onClick={() => void handleRequestAdvisory()}
          >
            {aiRecLoading ? "Evaluating..." : "Get AI Advice (Advisory)"}
          </button>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            disabled={pairIdx <= 0}
            onClick={() => setPairIdx((i) => Math.max(0, i - 1))}
          >
            Prev Pair
          </button>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            disabled={pairIdx >= pairs.length - 1}
            onClick={() => setPairIdx((i) => Math.min(pairs.length - 1, i + 1))}
          >
            Next Pair
          </button>
          <button type="button" className="btn btn-secondary" onClick={onClose}>
            Return to Rename Queue
          </button>
        </div>
      </header>

      <div className="comparison-advisory-bar">
        {active.isExact ? (
          <span>
            <strong>Exact Duplicate (SHA-256 identical):</strong> Both files have
            identical content; neither has better content quality.
            {aiRec && (
              <>
                {" "}
                <em>
                  Advisory filename/location preference ({aiRec.modelUsed}):{" "}
                  {aiRec.preferred}
                </em>{" "}
                — {aiRec.explanation}
              </>
            )}
            {aiRecError && <> (AI Advice Unavailable: {aiRecError})</>}
          </span>
        ) : aiRec ? (
          <span>
            <strong>
              AI Advisory Recommendation ({aiRec.modelUsed}): Prefer{" "}
              {aiRec.preferred}
            </strong>{" "}
            — {aiRec.explanation}
          </span>
        ) : aiRecError ? (
          <span>
            <strong>AI Advisory Unavailable:</strong> {aiRecError}
          </span>
        ) : (
          <span>
            <strong>Content-Similar Pair:</strong> Click &ldquo;Get AI Advice
            (Advisory)&rdquo; to evaluate quality/completeness locally.
          </span>
        )}
      </div>

      <div className="comparison-grid">
        <section className="panel comparison-pane" aria-label="File A">
          <div className="panel-header viewer-header-row">
            <div>
              <h3 className="panel-title">
                File A: {active.itemA.document.fileName}
              </h3>
              <p className="panel-subtitle">{active.itemA.document.directory}</p>
            </div>
            {paneA.extracted?.ocrApplied && (
              <span className="status-pill status-ok">OCR Merged (File A)</span>
            )}
          </div>
          {paneA.ocrError && (
            <div className="error-banner" role="alert">
              File A OCR failed: {paneA.ocrError}
            </div>
          )}
          <div className="comparison-viewer-body">
            <DocumentRenderer
              filePath={active.itemA.document.fullPath}
              needsOcr={Boolean(paneA.extracted?.needsOcr)}
              isOcrRunning={paneA.isOcrRunning}
              onRunOcr={(pages) =>
                void handlePaneOcr(active.itemA.document.fullPath, pages, setPaneA)
              }
            />
          </div>
        </section>

        <section className="panel comparison-pane" aria-label="File B">
          <div className="panel-header viewer-header-row">
            <div>
              <h3 className="panel-title">
                File B: {active.itemB.document.fileName}
              </h3>
              <p className="panel-subtitle">{active.itemB.document.directory}</p>
            </div>
            {paneB.extracted?.ocrApplied && (
              <span className="status-pill status-ok">OCR Merged (File B)</span>
            )}
          </div>
          {paneB.ocrError && (
            <div className="error-banner" role="alert">
              File B OCR failed: {paneB.ocrError}
            </div>
          )}
          <div className="comparison-viewer-body">
            <DocumentRenderer
              filePath={active.itemB.document.fullPath}
              needsOcr={Boolean(paneB.extracted?.needsOcr)}
              isOcrRunning={paneB.isOcrRunning}
              onRunOcr={(pages) =>
                void handlePaneOcr(active.itemB.document.fullPath, pages, setPaneB)
              }
            />
          </div>
        </section>
      </div>

      <footer className="comparison-footer">
        <span className="control-label">
          Zero-deletion policy: choosing a copy records your preference without
          deleting or overwriting any file.
          {currentDecision ? ` Current decision: ${currentDecision}` : ""}
        </span>
        <div className="toolbar-group">
          <button
            type="button"
            className={`btn ${
              currentDecision === "keepFileA" ? "btn-primary" : "btn-secondary"
            }`}
            onClick={() => choose("keepFileA")}
          >
            Keep File A
          </button>
          <button
            type="button"
            className={`btn ${
              currentDecision === "keepFileB" ? "btn-primary" : "btn-secondary"
            }`}
            onClick={() => choose("keepFileB")}
          >
            Keep File B
          </button>
          <button
            type="button"
            className={`btn ${
              currentDecision === "keepBoth" ? "btn-primary" : "btn-secondary"
            }`}
            onClick={() => choose("keepBoth")}
          >
            Keep Both
          </button>
        </div>
      </footer>
    </div>
  );
}
