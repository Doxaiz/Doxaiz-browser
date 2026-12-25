// Unit tests for newTabLayout.ts (run with `pnpm test` / `node --test`).
import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { COMPACT_TABLEAU_TILES, DEFAULT_LAYOUT, expandsOnWheel, parseLayout, parseLayoutJson, readLayout, serializeLayout, TABLEAU_LAYOUT_KEY } from "./newTabLayout.ts";

describe("parseLayoutJson", () => {
  it("returns defaults for null, undefined and empty input", () => {
    assert.deepEqual(parseLayoutJson(null), DEFAULT_LAYOUT);
    assert.deepEqual(parseLayoutJson(undefined), DEFAULT_LAYOUT);
    assert.deepEqual(parseLayoutJson("null"), DEFAULT_LAYOUT);
  });

  it("returns defaults for corrupt JSON", () => {
    assert.deepEqual(parseLayoutJson("{not json"), DEFAULT_LAYOUT);
    assert.deepEqual(parseLayoutJson(""), DEFAULT_LAYOUT);
  });

  it("returns defaults for non-object JSON", () => {
    assert.deepEqual(parseLayoutJson("42"), DEFAULT_LAYOUT);
    assert.deepEqual(parseLayoutJson('"x"'), DEFAULT_LAYOUT);
    assert.deepEqual(parseLayoutJson("[1,2]"), DEFAULT_LAYOUT);
  });

  it("returns defaults for an empty object", () => {
    assert.deepEqual(parseLayoutJson("{}"), DEFAULT_LAYOUT);
  });

  it("round-trips a full layout through serializeLayout", () => {
    const layout = {
      size: "large",
      width: "wide",
      view: "compact",
      backdrop: "space",
      clockFormat: "24h",
      dateFormat: "long",
      showClock: false,
      showDate: false,
      showHistory: false,
      showBookmarks: false,
      showDownloads: false,
      showTableau: false,
    };
    assert.deepEqual(parseLayoutJson(serializeLayout(layout)), layout);
  });

  it("falls back to defaults for invalid enum values", () => {
    const parsed = parseLayout({
      size: "huge",
      width: "huge",
      view: "huge",
      backdrop: "huge",
      clockFormat: "huge",
      dateFormat: "huge",
    });
    assert.equal(parsed.size, "medium");
    assert.equal(parsed.width, "standard");
    assert.equal(parsed.view, "full");
    assert.equal(parsed.backdrop, "bloom");
    assert.equal(parsed.clockFormat, "locale");
    assert.equal(parsed.dateFormat, "short");
  });

  it("seeds quick links from legacy showQuickActions", () => {
    const parsed = parseLayout({ showQuickActions: false });
    assert.equal(parsed.showHistory, false);
    assert.equal(parsed.showBookmarks, false);
    assert.equal(parsed.showDownloads, false);
    // Unrelated toggles keep their own defaults.
    assert.equal(parsed.showClock, true);
    assert.equal(parsed.showTableau, true);
  });

  it("lets explicit quick-link toggles override the legacy flag", () => {
    const parsed = parseLayout({ showQuickActions: false, showHistory: true });
    assert.equal(parsed.showHistory, true);
    assert.equal(parsed.showBookmarks, false);
    assert.equal(parsed.showDownloads, false);
  });
});

describe("readLayout", () => {
  it("returns defaults when storage is unavailable", () => {
    // Node has no localStorage: the ReferenceError path must fall back.
    assert.deepEqual(readLayout(), DEFAULT_LAYOUT);
  });

  it("reads and validates a stored layout", () => {
    const stored = serializeLayout({ ...DEFAULT_LAYOUT, view: "compact" });
    globalThis.localStorage = { getItem: (key) => (key === TABLEAU_LAYOUT_KEY ? stored : null) };
    try {
      assert.equal(readLayout().view, "compact");
    } finally {
      delete globalThis.localStorage;
    }
  });

  it("returns defaults when reading storage throws", () => {
    globalThis.localStorage = {
      getItem: () => {
        throw new Error("denied");
      },
    };
    try {
      assert.deepEqual(readLayout(), DEFAULT_LAYOUT);
    } finally {
      delete globalThis.localStorage;
    }
  });
});

describe("expandsOnWheel", () => {
  const hidden = COMPACT_TABLEAU_TILES + 1;
  it("reveals a compact Tableau by scrolling up over its hidden tiles", () => {
    assert.equal(expandsOnWheel("compact", false, false, hidden, -5), true);
  });
  it("leaves a full view, an expanded one and customize mode alone", () => {
    assert.equal(expandsOnWheel("full", false, false, hidden, -5), false);
    assert.equal(expandsOnWheel("compact", true, false, hidden, -5), false);
    assert.equal(expandsOnWheel("compact", false, true, hidden, -5), false);
  });
  it("stays still when every tile already shows or the wheel scrolls down", () => {
    assert.equal(expandsOnWheel("compact", false, false, COMPACT_TABLEAU_TILES, -5), false);
    assert.equal(expandsOnWheel("compact", false, false, hidden, 10), false);
    assert.equal(expandsOnWheel("compact", false, false, hidden, -4), false);
  });
});
