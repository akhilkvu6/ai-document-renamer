import { useMemo, useState } from "react";
import * as XLSX from "xlsx";

interface SpreadsheetViewerProps {
  base64Data: string;
}

const MAX_PREVIEW_ROWS = 200;

export function SpreadsheetViewer({ base64Data }: SpreadsheetViewerProps) {
  const workbook = useMemo(() => {
    return XLSX.read(base64Data, { type: "base64" });
  }, [base64Data]);

  const sheetNames = workbook.SheetNames;
  const [activeSheet, setActiveSheet] = useState<string>(sheetNames[0] ?? "");

  const currentSheetName = sheetNames.includes(activeSheet)
    ? activeSheet
    : sheetNames[0] ?? "";

  const rows = useMemo(() => {
    if (!currentSheetName) return [];
    const sheet = workbook.Sheets[currentSheetName];
    if (!sheet) return [];
    const raw = XLSX.utils.sheet_to_json<Array<string | number | boolean | null>>(
      sheet,
      { header: 1, defval: "" }
    );
    return raw.slice(0, MAX_PREVIEW_ROWS);
  }, [workbook, currentSheetName]);

  const maxCols = useMemo(() => {
    return rows.reduce((max, r) => Math.max(max, r.length), 0);
  }, [rows]);

  return (
    <div className="inner-viewer">
      <div className="sheet-tabs" role="tablist" aria-label="Worksheets">
        {sheetNames.map((name) => (
          <button
            key={name}
            type="button"
            role="tab"
            aria-selected={name === currentSheetName}
            className={`sheet-tab ${name === currentSheetName ? "sheet-tab-active" : ""}`}
            onClick={() => setActiveSheet(name)}
          >
            {name}
          </button>
        ))}
      </div>

      <div className="sheet-grid-scroll">
        {rows.length === 0 ? (
          <div className="viewer-empty-inline">Worksheet is empty.</div>
        ) : (
          <table className="sheet-table">
            <tbody>
              {rows.map((row, rIdx) => (
                <tr key={rIdx} className={rIdx === 0 ? "sheet-header-row" : ""}>
                  <td className="sheet-row-num">{rIdx + 1}</td>
                  {Array.from({ length: maxCols }).map((_, cIdx) => (
                    <td key={cIdx}>{String(row[cIdx] ?? "")}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
