import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { DocumentViewerPanel } from "./components/DocumentViewerPanel";
import { DuplicateComparisonView } from "./components/DuplicateComparisonView";
import { FilenamePanel } from "./components/FilenamePanel";
import { SettingsModal } from "./components/SettingsModal";
import { TopToolbar } from "./components/TopToolbar";
import {
  approveAndRename,
  checkOllamaStatus,
  discardAndSkip,
  extractDocumentContent,
  fetchSystemInfo,
  findContentSimilarPairs,
  generatePatternSuggestion,
  loadQueueFromPaths,
  persistAppSettings,
  pickFolder,
  pickMultipleFiles,
  pickSingleFile,
  predictAiFilename,
  recordDuplicateDecision,
  runOcrOnPages,
} from "./services/backend";
import type {
  AiFilenamePrediction,
  AppSettings,
  ContentSimilarPair,
  DuplicateDecision,
  ExtractedDocument,
  OllamaStatus,
  PatternSuggestion,
  QueueItem,
  QueueSnapshot,
} from "./types/app";

const INITIAL_SETTINGS: AppSettings = {
  namingPattern: "{course_code} {module} {part} {title}",
  ollamaEndpoint: "http://127.0.0.1:11434",
  ollamaModel: "",
  ocrLanguage: "eng",
  splitRatio: 0.62,
};

const EMPTY_QUEUE: QueueSnapshot = {
  phase: "idle",
  totalCount: 0,
  currentIndex: null,
  currentItem: null,
  items: [],
  renamedCount: 0,
  skippedCount: 0,
  skippedUnsupportedOnLoad: 0,
  exactDuplicateGroups: [],
};

export function App() {
  const [settings, setSettings] = useState<AppSettings>(INITIAL_SETTINGS);
  const [sqliteReady, setSqliteReady] = useState(false);
  const [ollamaStatus, setOllamaStatus] = useState<OllamaStatus | null>(null);
  const [showSettings, setShowSettings] = useState(false);

  const [splitRatio, setSplitRatio] = useState(INITIAL_SETTINGS.splitRatio);
  const [queue, setQueue] = useState<QueueSnapshot>(EMPTY_QUEUE);
  const [similarPairs, setSimilarPairs] = useState<ContentSimilarPair[]>([]);
  const [showComparison, setShowComparison] = useState(false);

  const [extracted, setExtracted] = useState<ExtractedDocument | null>(null);
  const [extractionError, setExtractionError] = useState<string | null>(null);
  const [isOcrRunning, setIsOcrRunning] = useState(false);

  const [patternSuggestion, setPatternSuggestion] =
    useState<PatternSuggestion | null>(null);
  const [aiPrediction, setAiPrediction] =
    useState<AiFilenamePrediction | null>(null);
  const [aiLoading, setAiLoading] = useState(false);
  const [aiError, setAiError] = useState<string | null>(null);

  const [notice, setNotice] = useState<string | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  const workspaceRef = useRef<HTMLDivElement | null>(null);
  const draggingRef = useRef(false);

  const refreshOllamaStatus = useCallback(() => {
    void checkOllamaStatus().then(setOllamaStatus).catch(() => {});
  }, []);

  useEffect(() => {
    let active = true;
    fetchSystemInfo()
      .then((info) => {
        if (!active) return;
        setSettings(info.settings);
        setSplitRatio(info.settings.splitRatio);
        setSqliteReady(info.sqliteReady);
        refreshOllamaStatus();
      })
      .catch(() => {
        // Keep shell functional if backend is not attached
      });
    return () => {
      active = false;
    };
  }, [refreshOllamaStatus]);

  const runNamingEngines = useCallback(
    async (filePath: string, doc: ExtractedDocument) => {
      try {
        const patternRes = await generatePatternSuggestion(filePath, doc);
        setPatternSuggestion(patternRes);
      } catch {
        setPatternSuggestion(null);
      }

      setAiPrediction(null);
      setAiError(null);
      setAiLoading(true);
      try {
        const aiRes = await predictAiFilename(filePath, doc);
        setAiPrediction(aiRes);
      } catch (err) {
        setAiError(err instanceof Error ? err.message : String(err));
      } finally {
        setAiLoading(false);
      }
    },
    []
  );

  // Extract content independently whenever active document changes, then run naming engines.
  useEffect(() => {
    const activeItem = queue.currentItem;
    if (!activeItem) {
      setExtracted(null);
      setExtractionError(null);
      setPatternSuggestion(null);
      setAiPrediction(null);
      setAiError(null);
      return;
    }

    let cancelled = false;
    setExtracted(null);
    setExtractionError(null);
    setPatternSuggestion(null);
    setAiPrediction(null);
    setAiError(null);

    extractDocumentContent(activeItem.document.fullPath)
      .then((doc) => {
        if (cancelled) return;
        setExtracted(doc);
        void runNamingEngines(activeItem.document.fullPath, doc);
      })
      .catch((err) => {
        if (!cancelled) {
          setExtractionError(err instanceof Error ? err.message : String(err));
        }
      });

    return () => {
      cancelled = true;
    };
  }, [queue.currentItem, runNamingEngines]);

  const handlePointerMove = useCallback((event: PointerEvent) => {
    if (!draggingRef.current || !workspaceRef.current) return;
    const rect = workspaceRef.current.getBoundingClientRect();
    if (rect.width <= 0) return;
    const nextRatio = Math.min(
      0.78,
      Math.max(0.35, (event.clientX - rect.left) / rect.width)
    );
    setSplitRatio(nextRatio);
  }, []);

  const handlePointerUp = useCallback(() => {
    if (!draggingRef.current) return;
    draggingRef.current = false;
    document.body.style.cursor = "";
    setSettings((prev) => {
      const updated = { ...prev, splitRatio };
      void persistAppSettings(updated);
      return updated;
    });
  }, [splitRatio]);

  useEffect(() => {
    window.addEventListener("pointermove", handlePointerMove);
    window.addEventListener("pointerup", handlePointerUp);
    return () => {
      window.removeEventListener("pointermove", handlePointerMove);
      window.removeEventListener("pointerup", handlePointerUp);
    };
  }, [handlePointerMove, handlePointerUp]);

  const refreshContentSimilarPairs = useCallback(async () => {
    try {
      const pairs = await findContentSimilarPairs();
      setSimilarPairs(pairs);
    } catch {
      // Exact duplicates still remain viewable
    }
  }, []);

  const handleSelection = async (picker: () => Promise<string[] | null>) => {
    setErrorBanner(null);
    setNotice(null);
    setSimilarPairs([]);
    try {
      setIsBusy(true);
      const selectedPaths = await picker();
      if (!selectedPaths || selectedPaths.length === 0) return;

      const snapshot = await loadQueueFromPaths(selectedPaths);
      setQueue(snapshot);
      if (snapshot.items.length >= 2) {
        void refreshContentSimilarPairs();
      }
      if (snapshot.totalCount === 0) {
        setNotice("No supported documents were found in the selection.");
      } else if (snapshot.skippedUnsupportedOnLoad > 0) {
        setNotice(
          `Loaded ${snapshot.totalCount} document(s). Ignored ${snapshot.skippedUnsupportedOnLoad} unsupported or temporary file(s).`
        );
      }
    } catch (err) {
      setErrorBanner(err instanceof Error ? err.message : String(err));
    } finally {
      setIsBusy(false);
    }
  };

  const handleRunOcr = async (pagesBase64Png: string[]) => {
    const activeItem = queue.currentItem;
    if (!activeItem) return;

    setErrorBanner(null);
    try {
      setIsOcrRunning(true);
      const updatedDoc = await runOcrOnPages(
        activeItem.document.fullPath,
        pagesBase64Png,
        settings.ocrLanguage
      );
      setExtracted(updatedDoc);
      setNotice(
        `Local Tesseract OCR (${settings.ocrLanguage}) merged into extracted content (${updatedDoc.fullTextCharCount.toLocaleString()} total chars).`
      );
      void runNamingEngines(activeItem.document.fullPath, updatedDoc);
      if (queue.items.length >= 2) {
        void refreshContentSimilarPairs();
      }
    } catch (err) {
      setErrorBanner(err instanceof Error ? err.message : String(err));
    } finally {
      setIsOcrRunning(false);
    }
  };

  const handleApproveAndRename = async (proposedStem: string) => {
    setErrorBanner(null);
    setNotice(null);
    try {
      setIsBusy(true);
      const res = await approveAndRename(proposedStem);
      setQueue(res.queue);
      setNotice(
        `Renamed to "${res.outcome.newFileName}" (SHA-256 verified).`
      );
    } catch (err) {
      setErrorBanner(err instanceof Error ? err.message : String(err));
    } finally {
      setIsBusy(false);
    }
  };

  const handleDiscardAndSkip = async () => {
    setErrorBanner(null);
    setNotice(null);
    try {
      setIsBusy(true);
      const snapshot = await discardAndSkip();
      setQueue(snapshot);
      setNotice("Skipped current document; original file unchanged.");
    } catch (err) {
      setErrorBanner(err instanceof Error ? err.message : String(err));
    } finally {
      setIsBusy(false);
    }
  };

  const handleOpenComparison = async () => {
    if (queue.items.length >= 2) {
      await refreshContentSimilarPairs();
    }
    setShowComparison(true);
  };

  const handleSaveSettings = async (updated: AppSettings) => {
    try {
      const saved = await persistAppSettings(updated);
      setSettings(saved);
      refreshOllamaStatus();
      if (queue.currentItem && extracted) {
        void runNamingEngines(queue.currentItem.document.fullPath, extracted);
      }
      setNotice("Settings saved locally.");
    } catch (err) {
      setErrorBanner(err instanceof Error ? err.message : String(err));
    }
  };

  const itemsByIndex = useMemo(() => {
    const map = new Map<number, QueueItem>();
    for (const item of queue.items) {
      map.set(item.index, item);
    }
    return map;
  }, [queue.items]);

  return (
    <div className="app-shell">
      <TopToolbar
        queue={queue}
        similarPairsCount={similarPairs.length}
        sqliteReady={sqliteReady}
        ollamaStatus={ollamaStatus}
        settings={settings}
        isBusy={isBusy}
        onSelectSingleFile={() => void handleSelection(pickSingleFile)}
        onSelectMultipleFiles={() => void handleSelection(pickMultipleFiles)}
        onSelectFolder={() => void handleSelection(pickFolder)}
        onOpenDuplicateComparison={() => void handleOpenComparison()}
        onOpenSettings={() => setShowSettings(true)}
      />

      {showSettings && (
        <SettingsModal
          settings={settings}
          ollamaStatus={ollamaStatus}
          onSave={(updated) => void handleSaveSettings(updated)}
          onRefreshOllama={refreshOllamaStatus}
          onClose={() => setShowSettings(false)}
        />
      )}

      {showComparison && (
        <DuplicateComparisonView
          itemsByIndex={itemsByIndex}
          exactGroups={queue.exactDuplicateGroups}
          similarPairs={similarPairs}
          ocrLanguage={settings.ocrLanguage}
          onRecordDecision={(pairId, decision: DuplicateDecision) => {
            void recordDuplicateDecision(pairId, decision);
          }}
          onOcrUpdated={() => {
            void refreshContentSimilarPairs();
          }}
          onClose={() => setShowComparison(false)}
        />
      )}

      <main className="workspace" ref={workspaceRef}>
        <div
          className="pane pane-left"
          style={{ width: `${(splitRatio * 100).toFixed(2)}%` }}
        >
          <DocumentViewerPanel
            phase={queue.phase}
            currentItem={queue.currentItem}
            extracted={extracted}
            extractionError={extractionError}
            isOcrRunning={isOcrRunning}
            onRunOcr={(pages) => void handleRunOcr(pages)}
            renamedCount={queue.renamedCount}
            skippedCount={queue.skippedCount}
          />
        </div>

        <div
          className="splitter"
          role="separator"
          aria-orientation="vertical"
          aria-label="Resize document viewer and filename panels"
          onPointerDown={() => {
            draggingRef.current = true;
            document.body.style.cursor = "col-resize";
          }}
        />

        <div
          className="pane pane-right"
          style={{ width: `${((1 - splitRatio) * 100).toFixed(2)}%` }}
        >
          <FilenamePanel
            settings={settings}
            currentItem={queue.currentItem}
            patternSuggestion={patternSuggestion}
            aiPrediction={aiPrediction}
            aiLoading={aiLoading}
            aiError={aiError}
            notice={notice}
            errorBanner={errorBanner}
            isBusy={isBusy}
            onRetryAi={() => {
              if (queue.currentItem && extracted) {
                void runNamingEngines(
                  queue.currentItem.document.fullPath,
                  extracted
                );
              }
            }}
            onApproveAndRename={(stem) => void handleApproveAndRename(stem)}
            onDiscardAndSkip={() => void handleDiscardAndSkip()}
          />
        </div>
      </main>
    </div>
  );
}

export default App;
