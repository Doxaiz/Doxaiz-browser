/** An original Doxaiz monogram; deliberately independent of upstream artwork. */
export function ProductMark({ size = 40 }: { size?: number }) {
  return (
    <span
      aria-hidden="true"
      className="inline-flex shrink-0 select-none items-center justify-center rounded-2xl bg-gradient-to-br from-sky-500 to-indigo-700 font-bold leading-none text-white shadow-sm"
      style={{ width: size, height: size, fontSize: size * 0.48 }}
    >
      D
    </span>
  );
}
