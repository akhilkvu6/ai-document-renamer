import { useEffect, useRef, useState } from "react";
import { renderAsync } from "docx-preview";

interface DocxViewerProps {
  base64Data: string;
}

function base64ToArrayBuffer(base64: string): ArrayBuffer {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes.buffer;
}

export function DocxViewer({ base64Data }: DocxViewerProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    let cancelled = false;
    setError(null);
    el.innerHTML = "";

    renderAsync(base64ToArrayBuffer(base64Data), el, undefined, {
      inWrapper: true,
      ignoreWidth: false,
      ignoreHeight: false,
    }).catch((err) => {
      if (!cancelled) {
        setError(err instanceof Error ? err.message : String(err));
      }
    });

    return () => {
      cancelled = true;
    };
  }, [base64Data]);

  if (error) {
    return (
      <div className="error-banner" role="alert">
        DOCX render error: {error}
      </div>
    );
  }

  return <div ref={containerRef} className="docx-scroll" />;
}
