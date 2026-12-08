export interface AppSettings {
  namingPattern: string;
  ollamaEndpoint: string;
  ollamaModel: string;
  ocrLanguage: string;
  splitRatio: number;
}

export interface SystemInfo {
  appVersion: string;
  sqliteReady: boolean;
  libreofficeAvailable?: boolean;
  tesseractAvailable?: boolean;
  settings: AppSettings;
}

export type FilenameOptionKind = "pattern" | "ai" | "custom";

export interface DiscoveredDocument {
  fullPath: string;
  directory: string;
  fileName: string;
  stem: string;
  extension: string;
  sizeBytes: number;
}

export type QueuePhase = "idle" | "readyForDecision" | "queueComplete";
export type ItemDisposition = "pending" | "renamed" | "skipped";
export type DuplicateKind = "exactDuplicate" | "contentSimilar";
export type DuplicateDecision = "keepFileA" | "keepFileB" | "keepBoth";

export interface QueueItem {
  index: number;
  document: DiscoveredDocument;
  sha256: string | null;
  disposition: ItemDisposition;
  renamedTo: string | null;
  exactDuplicateGroupId: number | null;
}

export interface ExactDuplicateGroup {
  groupId: number;
  kind: DuplicateKind;
  sha256: string;
  itemIndices: number[];
}

export interface ContentSimilarPair {
  pairId: string;
  kind: DuplicateKind;
  indexA: number;
  indexB: number;
  similarityScore: number;
  decision: DuplicateDecision | null;
}

export interface QueueSnapshot {
  phase: QueuePhase;
  totalCount: number;
  currentIndex: number | null;
  currentItem: QueueItem | null;
  items: QueueItem[];
  renamedCount: number;
  skippedCount: number;
  skippedUnsupportedOnLoad: number;
  exactDuplicateGroups: ExactDuplicateGroup[];
}

export interface ValidationResult {
  isValid: boolean;
  normalizedFileName: string;
  destinationPath: string;
  isCollision: boolean;
  isUnchanged: boolean;
  errors: string[];
  warnings: string[];
}

export interface RenameOutcome {
  oldPath: string;
  newPath: string;
  newFileName: string;
  sha256Before: string;
  sha256After: string;
  integrityVerified: boolean;
}

export interface ApproveRenameResponse {
  outcome: RenameOutcome;
  queue: QueueSnapshot;
}

export interface ViewerPayload {
  originalFormat: string;
  renderFormat: string;
  base64Data: string;
  convertedViaLibreoffice: boolean;
  notice: string | null;
}

export interface ExtractedDocument {
  format: string;
  pageOrSheetCount: number;
  title: string | null;
  headings: string[];
  tocLines: string[];
  fullTextCharCount: number;
  sampledText: string;
  normalizedFullText: string;
  needsOcr: boolean;
  ocrApplied: boolean;
  extractionNotes: string[];
}

export interface OllamaStatus {
  reachable: boolean;
  endpoint: string;
  availableModels: string[];
  configuredModel: string;
  configuredModelAvailable: boolean;
  statusMessage: string;
}

export interface PatternMetadata {
  title: string | null;
  subject: string | null;
  courseCode: string | null;
  module: string | null;
  part: string | null;
  date: string | null;
  docType: string | null;
  institution: string | null;
}

export interface PatternSuggestion {
  patternUsed: string;
  stem: string;
  validation: ValidationResult;
  extractedMetadata: PatternMetadata;
}

export type ConfidenceLevel = "high" | "medium" | "low";

export interface AiFilenamePrediction {
  modelUsed: string;
  title: string | null;
  subject: string | null;
  courseCode: string | null;
  module: string | null;
  part: string | null;
  date: string | null;
  docType: string | null;
  institution: string | null;
  suggestedStem: string;
  confidence: ConfidenceLevel;
  explanation: string;
  uncertaintyNotes: string | null;
  validation: ValidationResult;
}

export interface DuplicateComparisonInput {
  isExactDuplicate: boolean;
  fileAName: string;
  fileADir: string;
  fileAOcrApplied: boolean;
  fileACharCount: number;
  fileASample: string;
  fileBName: string;
  fileBDir: string;
  fileBOcrApplied: boolean;
  fileBCharCount: number;
  fileBSample: string;
}

export interface AiDuplicateRecommendation {
  modelUsed: string;
  preferred: "A" | "B" | "Equal" | string;
  explanation: string;
  isExactDuplicate: boolean;
  advisoryOnly: boolean;
}
