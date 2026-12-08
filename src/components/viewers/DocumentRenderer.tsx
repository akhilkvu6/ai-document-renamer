import { useEffect, useState } from "react";
import { readDocumentForViewer } from "../../services/backend";
import type { ViewerPayload } from "../../types/app";
import { DocxViewer } from "./DocxViewer";
import { PdfViewer } from "./PdfViewer";
import { SpreadsheetViewer } from "./SpreadsheetViewer";
import { TextViewer } from "./TextViewer";

interface DocumentRendererProps {
  filePath: string;
  needsOcr?: boolean;
  onRunOcr?: (pagesBase64Png: string[]) => void;
  isOcrRunning?: boolean;
}

export function DocumentRenderer({
  filePath,
  needsOcr = false,
  onRunOcr,
  isOcrRunning = false,
}: DocumentRendererProps) {
  const [payload, setPayload] = useState<ViewerPayload | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    setPayload(null);

    readDocumentForViewer(filePath)
      .then((res) => {
        if (!cancelled) setPayload(res);
      })
      .catch((err) => {
        if (!cancelled) {
          setError(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [filePath]);

  if (loading) {
    return <div className="viewer-empty-inline">Loading document preview...</div>;
  }

  if (error) {
    return (
      <div className="viewer-error-wrap">
        <div className="error-banner" role="alert">
          {error}
        </div>
      </div>
    );
  }

  if (!payload) return null;

  return (
    <div className="renderer-root">
      {payload.notice && <div className="warn-banner">{payload.notice}</div>}
      {payload.renderFormat === "pdf" && (
        <PdfViewer
          base64Data={payload.base64Data}
          needsOcr={needsOcr}
          onRunOcr={onRunOcr}
          isOcrRunning={isOcrRunning}
        />
      )}
      {(payload.renderFormat === "xlsx" ||
        payload.renderFormat === "xls" ||
        payload.renderFormat === "csv") && (
        <SpreadsheetViewer base64Data={payload.base64Data} />
      )}
      {payload.renderFormat === "docx" && (
        <DocxViewer base64Data={payload.base64Data} />
      )}
      {payload.renderFormat === "txt" && (
        <TextViewer base64Data={payload.base64Data} />
      )}
    </div>
  );
}
