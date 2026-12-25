// Doxaiz new-tab Tableau layout: pure parsing and defaults.
//
// The new-tab page stores its layout in localStorage under
// TABLEAU_LAYOUT_KEY. Parsing lives here (not in the React component) so
// it can be unit-tested without a DOM and shared by the storage-event
// sync between open pages.

export type TableauSize = "small" | "medium" | "large";
export type TableauWidth = "narrow" | "standard" | "wide";
export type TableauView = "full" | "compact";
export type TableauBackdrop = "bloom" | "sky" | "sand" | "plain" | "space";
export type ClockFormat = "locale" | "12h" | "24h";
export type DateFormat = "short" | "long";

export type TableauLayout = {
  size: TableauSize;
  width: TableauWidth;
  view: TableauView;
  backdrop: TableauBackdrop;
  clockFormat: ClockFormat;
  dateFormat: DateFormat;
  showClock: boolean;
  showDate: boolean;
  showHistory: boolean;
  showBookmarks: boolean;
  showDownloads: boolean;
  showTableau: boolean;
};

export const TABLEAU_LAYOUT_KEY = "doxaiz-newtab-layout-v1";

/** Tiles the compact Tableau shows before it is expanded. */
export const COMPACT_TABLEAU_TILES = 6;

export const DEFAULT_LAYOUT: TableauLayout = {
  size: "medium",
  width: "standard",
  view: "full",
  backdrop: "bloom",
  clockFormat: "locale",
  dateFormat: "short",
  showClock: true,
  showDate: true,
  showHistory: true,
  showBookmarks: true,
  showDownloads: true,
  showTableau: true,
};

/** A saved layout as parsed JSON, before validation. */
type SavedLayout = Partial<TableauLayout> & { showQuickActions?: boolean };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * Validate an already-parsed saved layout, filling in defaults.
 * Unknown or missing fields fall back to the default; the legacy
 * `showQuickActions` flag (before quick links were split into three
 * toggles) seeds each of them when they are absent.
 */
export function parseLayout(value: unknown): TableauLayout {
  if (!isRecord(value)) return DEFAULT_LAYOUT;
  const saved = value as SavedLayout;
  const legacyQuickActions = saved.showQuickActions !== false;
  const quick = (field: unknown): boolean =>
    typeof field === "boolean" ? field : legacyQuickActions;
  return {
    size: saved.size === "small" || saved.size === "large" ? saved.size : "medium",
    width: saved.width === "narrow" || saved.width === "wide" ? saved.width : "standard",
    view: saved.view === "compact" ? "compact" : "full",
    backdrop:
      saved.backdrop === "sky" ||
      saved.backdrop === "sand" ||
      saved.backdrop === "plain" ||
      saved.backdrop === "space"
        ? saved.backdrop
        : "bloom",
    clockFormat: saved.clockFormat === "12h" || saved.clockFormat === "24h" ? saved.clockFormat : "locale",
    dateFormat: saved.dateFormat === "long" ? "long" : "short",
    showClock: saved.showClock !== false,
    showDate: saved.showDate !== false,
    showHistory: quick(saved.showHistory),
    showBookmarks: quick(saved.showBookmarks),
    showDownloads: quick(saved.showDownloads),
    showTableau: saved.showTableau !== false,
  };
}

/**
 * Parse a raw localStorage value (JSON text, or null when unset).
 * Corrupt JSON falls back to the default layout.
 */
export function parseLayoutJson(raw: string | null | undefined): TableauLayout {
  if (raw == null) return DEFAULT_LAYOUT;
  try {
    return parseLayout(JSON.parse(raw));
  } catch {
    return DEFAULT_LAYOUT;
  }
}

/** Serialize a layout for localStorage. */
export function serializeLayout(layout: TableauLayout): string {
  return JSON.stringify(layout);
}

/**
 * Read the saved layout from localStorage. Falls back to the defaults
 * when storage is unavailable (private browsing, disabled storage).
 */
export function readLayout(): TableauLayout {
  try {
    return parseLayoutJson(localStorage.getItem(TABLEAU_LAYOUT_KEY));
  } catch {
    return DEFAULT_LAYOUT;
  }
}

/**
 * Whether a wheel gesture over the Tableau reveals the rest of a compact
 * view: scrolling up (deltaY below −4) on a compact Tableau that still
 * hides tiles, outside customize mode. The explicit toggle button stays
 * the discoverable alternative for touch and keyboard.
 */
export function expandsOnWheel(
  view: TableauView,
  expanded: boolean,
  customizing: boolean,
  tileCount: number,
  deltaY: number,
): boolean {
  return view === "compact" && !expanded && !customizing && tileCount > COMPACT_TABLEAU_TILES && deltaY < -4;
}
