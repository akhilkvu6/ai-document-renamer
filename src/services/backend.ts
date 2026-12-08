import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AiDuplicateRecommendation,
  AiFilenamePrediction,
  AppSettings,
  ApproveRenameResponse,
  ContentSimilarPair,
  DuplicateComparisonInput,
  DuplicateDecision,
  ExtractedDocument,
  OllamaStatus,
  PatternSuggestion,
  QueueSnapshot,
  SystemInfo,
  ValidationResult,
  ViewerPayload,
} from "../types/app";

const DEFAULT_SETTINGS: AppSettings = {
  namingPattern: "{course_code} {module} {part} {title}",
  ollamaEndpoint: "http://127.0.0.1:11434",
  ollamaModel: "",
  ocrLanguage: "eng",
  splitRatio: 0.62,
};

const SUPPORTED_FILTER = [
  {
    name: "Supported Documents",
    extensions: [
      "pdf",
      "xls",
      "xlsx",
      "doc",
      "docx",
      "ppt",
      "pptx",
      "txt",
      "csv",
      "rtf",
    ],
  },
];

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function fetchSystemInfo(): Promise<SystemInfo> {
  if (!isTauriRuntime()) {
    return {
      appVersion: "0.1.0",
      sqliteReady: false,
      libreofficeAvailable: false,
      tesseractAvailable: false,
      settings: DEFAULT_SETTINGS,
    };
  }
  return invoke<SystemInfo>("get_system_info");
}

export async function persistAppSettings(
  settings: AppSettings
): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    return settings;
  }
  return invoke<AppSettings>("save_app_settings", { settings });
}

export async function pickSingleFile(): Promise<string[] | null> {
  if (!isTauriRuntime()) {
    throw new Error("Native file dialog requires the Tauri desktop runtime.");
  }
  const selected = await open({
    multiple: false,
    directory: false,
    filters: SUPPORTED_FILTER,
  });
  return typeof selected === "string" ? [selected] : null;
}

export async function pickMultipleFiles(): Promise<string[] | null> {
  if (!isTauriRuntime()) {
    throw new Error("Native file dialog requires the Tauri desktop runtime.");
  }
  const selected = await open({
    multiple: true,
    directory: false,
    filters: SUPPORTED_FILTER,
  });
  return Array.isArray(selected) ? selected : null;
}

export async function pickFolder(): Promise<string[] | null> {
  if (!isTauriRuntime()) {
    throw new Error("Native folder dialog requires the Tauri desktop runtime.");
  }
  const selected = await open({
    multiple: false,
    directory: true,
  });
  return typeof selected === "string" ? [selected] : null;
}

export async function loadQueueFromPaths(
  paths: string[]
): Promise<QueueSnapshot> {
  return invoke<QueueSnapshot>("load_queue_from_paths", { paths });
}

export async function validateDestinationFilename(
  sourcePath: string,
  proposedStem: string
): Promise<ValidationResult> {
  return invoke<ValidationResult>("validate_destination_filename_cmd", {
    sourcePath,
    proposedStem,
  });
}

export async function approveAndRename(
  proposedStem: string
): Promise<ApproveRenameResponse> {
  return invoke<ApproveRenameResponse>("approve_and_rename", { proposedStem });
}

export async function discardAndSkip(): Promise<QueueSnapshot> {
  return invoke<QueueSnapshot>("discard_and_skip");
}

export async function readDocumentForViewer(
  path: string
): Promise<ViewerPayload> {
  return invoke<ViewerPayload>("read_document_for_viewer", { path });
}

export async function extractDocumentContent(
  path: string
): Promise<ExtractedDocument> {
  return invoke<ExtractedDocument>("extract_document_cmd", { path });
}

export async function runOcrOnPages(
  filePath: string,
  pagesBase64Png: string[],
  language: string
): Promise<ExtractedDocument> {
  return invoke<ExtractedDocument>("run_ocr_on_pages_cmd", {
    filePath,
    pagesBase64Png,
    language,
  });
}

export async function findContentSimilarPairs(): Promise<ContentSimilarPair[]> {
  return invoke<ContentSimilarPair[]>("find_content_similar_pairs_cmd");
}

export async function recordDuplicateDecision(
  pairId: string,
  decision: DuplicateDecision
): Promise<void> {
  return invoke<void>("record_duplicate_decision", { pairId, decision });
}

export async function checkOllamaStatus(): Promise<OllamaStatus> {
  if (!isTauriRuntime()) {
    return {
      reachable: false,
      endpoint: "http://127.0.0.1:11434",
      availableModels: [],
      configuredModel: "",
      configuredModelAvailable: false,
      statusMessage: "Ollama status check requires Tauri desktop runtime.",
    };
  }
  return invoke<OllamaStatus>("check_ollama_status_cmd");
}

export async function generatePatternSuggestion(
  sourcePath: string,
  doc: ExtractedDocument
): Promise<PatternSuggestion> {
  return invoke<PatternSuggestion>("generate_pattern_suggestion_cmd", {
    sourcePath,
    doc,
  });
}

export async function predictAiFilename(
  sourcePath: string,
  doc: ExtractedDocument
): Promise<AiFilenamePrediction> {
  return invoke<AiFilenamePrediction>("predict_ai_filename_cmd", {
    sourcePath,
    doc,
  });
}

export async function recommendDuplicatePreference(
  input: DuplicateComparisonInput
): Promise<AiDuplicateRecommendation> {
  return invoke<AiDuplicateRecommendation>(
    "recommend_duplicate_preference_cmd",
    { input }
  );
}
