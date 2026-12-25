// Unit tests for favoriteOrder.ts (run with `pnpm test` / `node --test`).
import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { clampRestoreIndex, moveIndexInFullOrder, visiblePosition } from "./favoriteOrder.ts";

describe("moveIndexInFullOrder", () => {
  it("moves a tile before its target", () => {
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "c", "a", "before"), 0);
  });

  it("moves a tile after its target", () => {
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "a", "c", "after"), 2);
  });

  it("returns null for the same tile", () => {
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "a", "a", "after"), null);
  });

  it("returns null for unknown ids", () => {
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "x", "a", "before"), null);
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "a", "x", "before"), null);
  });

  it("returns null when the tile is already in place", () => {
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "b", "a", "after"), null);
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "b", "c", "before"), null);
  });

  it("anchors to the full order, not the visible subset", () => {
    // Visible subset is ["a", "c"]; full order has "b" between them.
    // Moving "c" before "a" must land at index 0 of the full order.
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "c", "a", "before"), 0);
    // Moving "a" after "c" must land at the end of the full order.
    assert.equal(moveIndexInFullOrder(["a", "b", "c"], "a", "c", "after"), 2);
  });
});

describe("visiblePosition and clampRestoreIndex", () => {
  it("computes the 1-based visible position", () => {
    assert.equal(visiblePosition(["a", "c"], "a", "before"), 1);
    assert.equal(visiblePosition(["a", "c"], "a", "after"), 2);
    assert.equal(visiblePosition(["a", "c"], "c", "after"), 3);
    assert.equal(visiblePosition(["a", "c"], "x", "after"), null);
  });

  it("clamps a restore index into [0, length]", () => {
    assert.equal(clampRestoreIndex(1, 3), 1);
    assert.equal(clampRestoreIndex(-1, 3), 0);
    assert.equal(clampRestoreIndex(99, 3), 3);
    assert.equal(clampRestoreIndex(Number.NaN, 3), 0);
  });
});
