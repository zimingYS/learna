export interface RecordEntryDraft {
  key: string;
  projectId: string;
  content: string;
  minutes: string;
  aiExcluded: boolean;
}

let fallbackKey = 0;

function createKey(): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  fallbackKey += 1;
  return `entry-${Date.now()}-${fallbackKey}`;
}

export function createEmptyEntryDraft(projectId = ""): RecordEntryDraft {
  return {
    key: createKey(),
    projectId,
    content: "",
    minutes: "",
    aiExcluded: false,
  };
}

export function sumDraftMinutes(entries: RecordEntryDraft[]): number {
  return entries.reduce((sum, entry) => {
    const parsed = Number.parseInt(entry.minutes, 10);
    return sum + (Number.isFinite(parsed) && parsed > 0 ? parsed : 0);
  }, 0);
}
