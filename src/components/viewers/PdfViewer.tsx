import { useEffect, useRef, useState } from "react";
import * as pdfjsLib from "pdfjs-dist";
import type { PDFDocumentProxy } from "pdfjs-dist";

pdfjsLib.GlobalWorkerOptions.workerSrc = new URL(
  "pdfjs-dist/build/pdf.worker.min.mjs",
  import.meta.url
).toString();

interface PdfViewerProps {
  base64Data: string;
  needsOcr?: boolean;
  onRunOcr?: (pagesBase64Png: string[]) => void;
  isOcrRunning?: boolean;
}

function base64ToUint8Array(base64: string): Uint8Array {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

export function PdfViewer({
  base64Data,
  needsOcr = false,
  onRunOcr,
  isOcrRunning = false,
}: PdfViewerProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [pdfDoc, setPdfDoc] = useState<PDFDocumentProxy | null>(null);
  const [pageNumber, setPageNumber] = useState(1);
  const [numPages, setNumPages] = useState(0);
  const [scale, setScale] = useState(1.15);
  const [renderError, setRenderError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setRenderError(null);
    setPageNumber(1);

    const loadingTask = pdfjsLib.getDocument({
      data: base64ToUint8Array(base64Data),
    });

    loadingTask.promise
      .then((doc) => {
        if (cancelled) {
          void loadingTask.destroy();
          return;
        }
        setPdfDoc(doc);
        setNumPages(doc.numPages);
      })
      .catch((err) => {
        if (!cancelled) {
          setRenderError(err instanceof Error ? err.message : String(err));
        }
      });

    return () => {
      cancelled = true;
    };
  }, [base64Data]);

  useEffect(() => {
    if (!pdfDoc || !canvasRef.current) return;
    let cancelled = false;

    pdfDoc
      .getPage(pageNumber)
      .then((page) => {
        if (cancelled || !canvasRef.current) return;
        const viewport = page.getViewport({ scale });
        const canvas = canvasRef.current;
        const context = canvas.getContext("2d");
        if (!context) return;

        canvas.height = viewport.height;
        canvas.width = viewport.width;

        return page.render({ canvasContext: context, canvas, viewport }).promise;
      })
      .catch((err) => {
        if (!cancelled) {
          setRenderError(err instanceof Error ? err.message : String(err));
        }
      });

    return () => {
      cancelled = true;
    };
  }, [pdfDoc, pageNumber, scale]);

  const handleTriggerOcr = async () => {
    if (!pdfDoc || !onRunOcr) return;
    const pagesToOcr = Math.min(pdfDoc.numPages, 5);
    const pngPages: string[] = [];

    for (let p = 1; p <= pagesToOcr; p++) {
      const page = await pdfDoc.getPage(p);
      const viewport = page.getViewport({ scale: 2.0 });
      const offscreen = document.createElement("canvas");
      offscreen.width = viewport.width;
      offscreen.height = viewport.height;
      const ctx = offscreen.getContext("2d");
      if (!ctx) continue;
      await page.render({ canvasContext: ctx, canvas: offscreen, viewport }).promise;
      const dataUrl = offscreen.toDataURL("image/png");
      const base64 = dataUrl.split(",")[1];
      if (base64) pngPages.push(base64);
    }

    onRunOcr(pngPages);
  };

  if (renderError) {
    return (
      <div className="error-banner" role="alert">
        PDF render error: {renderError}
      </div>
    );
  }

  return (
    <div className="inner-viewer">
      <div className="viewer-controls">
        <div className="control-group">
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            disabled={pageNumber <= 1}
            onClick={() => setPageNumber((p) => Math.max(1, p - 1))}
          >
            Prev
          </button>
          <span className="control-label">
            Page {pageNumber} / {numPages || "?"}
          </span>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            disabled={pageNumber >= numPages}
            onClick={() => setPageNumber((p) => Math.min(numPages, p + 1))}
          >
            Next
          </button>
        </div>

        <div className="control-group">
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => setScale((s) => Math.max(0.6, +(s - 0.15).toFixed(2)))}
          >
            -
          </button>
          <span className="control-label">{Math.round(scale * 100)}%</span>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => setScale((s) => Math.min(2.4, +(s + 0.15).toFixed(2)))}
          >
            +
          </button>
          {needsOcr && onRunOcr && (
            <button
              type="button"
              className="btn btn-primary btn-sm"
              disabled={isOcrRunning || !pdfDoc}
              onClick={() => void handleTriggerOcr()}
            >
              {isOcrRunning ? "Running OCR..." : "Run Local OCR"}
            </button>
          )}
        </div>
      </div>

      <div className="pdf-canvas-scroll">
        <canvas ref={canvasRef} className="pdf-canvas" />
      </div>
    </div>
  );
}
