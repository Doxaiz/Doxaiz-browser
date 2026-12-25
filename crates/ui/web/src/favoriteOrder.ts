// Doxaiz favorite-tile order: pure index math for the Tableau.
//
// Favorite order is shared across spaces and profiles. A tile move is
// anchored to the target's position in the full favorite order, not just
// the visible subset on the current Tableau. These helpers keep that
// math testable without the bridge or React.

export type TileSide = "before" | "after";

/**
 * The index to pass to `move_favorite` so tile `id` lands immediately
 * `side` of `targetId` in `fullOrder`. Returns null when the move is a
 * no-op (same tile, unknown ids, or already in place).
 */
export function moveIndexInFullOrder(
  fullOrder: readonly string[],
  id: string,
  targetId: string,
  side: TileSide,
): number | null {
  if (id === targetId) return null;
  const originalIndex = fullOrder.indexOf(id);
  if (originalIndex < 0) return null;
  const order = fullOrder.filter((tileId) => tileId !== id);
  const targetIndex = order.indexOf(targetId);
  if (targetIndex < 0) return null;
  const index = targetIndex + (side === "after" ? 1 : 0);
  if (index === originalIndex) return null;
  return index;
}

/**
 * The 1-based position of the moved tile within the visible Tableau
 * after the move, for the screen-reader announcement. `visibleOrder`
 * is the visible tiles without the moved tile. Returns null when the
 * target is not visible.
 */
export function visiblePosition(
  visibleOrder: readonly string[],
  targetId: string,
  side: TileSide,
): number | null {
  const visibleTarget = visibleOrder.indexOf(targetId);
  if (visibleTarget < 0) return null;
  return visibleTarget + (side === "after" ? 2 : 1);
}

/**
 * Clamp a restore index (for undo) into `[0, length]`. A removed tile's
 * original index can exceed the list if favorites changed meanwhile.
 */
export function clampRestoreIndex(index: number, length: number): number {
  if (!Number.isFinite(index)) return 0;
  if (index < 0) return 0;
  if (index > length) return length;
  return Math.floor(index);
}
