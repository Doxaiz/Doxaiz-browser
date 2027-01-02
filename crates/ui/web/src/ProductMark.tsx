import iconUrl from "./assets/icon.png";

/**
 * The Doxaiz app icon (crystal mark). Rendered from the master artwork in
 * `packaging/icons/doxaiz-1024.png` by `tools/render-doxaiz-icons.mjs`.
 */
export function ProductMark({ size = 40 }: { size?: number }) {
  return (
    <img
      src={iconUrl}
      width={size}
      height={size}
      alt=""
      aria-hidden="true"
      draggable={false}
      className="inline-flex shrink-0 select-none"
      style={{ width: size, height: size }}
    />
  );
}
