import { useMemo } from "react";

interface TextViewerProps {
  base64Data: string;
}

export function TextViewer({ base64Data }: TextViewerProps) {
  const text = useMemo(() => {
    const binary = atob(base64Data);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i++) {
      bytes[i] = binary.charCodeAt(i);
    }
    return new TextDecoder("utf-8", { fatal: false }).decode(bytes);
  }, [base64Data]);

  return (
    <div className="text-viewer-scroll">
      <pre className="text-viewer-pre">{text}</pre>
    </div>
  );
}
