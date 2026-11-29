// Per-tag-type SVG icons in the original NBT Studio style: colored rounded
// squares with a letter/symbol, so the type reads at a glance without text
// badges. Folder/File/Chunk keep pictorial shapes.

const LETTER_COLORS: Record<string, string> = {
  Byte: "#3b6ea5",
  Short: "#7c5cad",
  Int: "#c0392b",
  Long: "#16a085",
  Float: "#27ae60",
  Double: "#8e6d1f",
  String: "#e67e22",
  Compound: "#d35400",
  List: "#2980b9",
  ByteArray: "#3b6ea5",
  IntArray: "#c0392b",
  LongArray: "#16a085",
};

const LETTER_GLYPHS: Record<string, string> = {
  Byte: "B",
  Short: "S",
  Int: "I",
  Long: "L",
  Float: "f",
  Double: "d",
  String: "“”",
  Compound: "{}",
  List: "[]",
  ByteArray: "B·",
  IntArray: "I·",
  LongArray: "L·",
};

function letterSvg(tagType: string): string {
  const color = LETTER_COLORS[tagType] ?? "#909399";
  const glyph = LETTER_GLYPHS[tagType] ?? "?";
  const fontSize = glyph.length > 1 ? 6.5 : 8;
  return (
    `<svg viewBox="0 0 12 12" width="13" height="13">` +
    `<rect x="0.5" y="0.5" width="11" height="11" rx="2.5" fill="${color}" stroke="rgba(0,0,0,0.25)" stroke-width="0.5"/>` +
    `<text x="6" y="${glyph.length > 1 ? 8.4 : 8.8}" text-anchor="middle" font-size="${fontSize}" ` +
    `font-family="Consolas, monospace" font-weight="bold" fill="white">${glyph}</text></svg>`
  );
}

export function tagIconSvg(tagType: string): string {
  switch (tagType) {
    case "Byte":
    case "Short":
    case "Int":
    case "Long":
    case "Float":
    case "Double":
    case "String":
    case "Compound":
    case "List":
    case "ByteArray":
    case "IntArray":
    case "LongArray":
      return letterSvg(tagType);
    case "Chunk":
      return (
        `<svg viewBox="0 0 12 12" width="13" height="13">` +
        `<path d="M2 4 l4-2 4 2 v4 l-4 2 -4-2 z" fill="#8e44ad"/>` +
        `<path d="M6 2 v4 l4-2" fill-opacity="0.55" fill="#8e44ad"/></svg>`
      );
    case "Folder":
      return (
        `<svg viewBox="0 0 12 12" width="13" height="13">` +
        `<path d="M1 2.5 a1 1 0 0 1 1 -1 h3 l1.2 1.4 h3.8 a1 1 0 0 1 1 1 v5.6 a1 1 0 0 1 -1 1 h-8 a1 1 0 0 1 -1 -1 z" fill="#f0b429"/></svg>`
      );
    case "File":
      return (
        `<svg viewBox="0 0 12 12" width="13" height="13">` +
        `<path d="M3 1.5 h4 l2.5 2.5 v6.5 a0.8 0.8 0 0 1 -0.8 0.8 h-5.7 a0.8 0.8 0 0 1 -0.8 -0.8 v-8.2 a0.8 0.8 0 0 1 0.8 -0.8 z" fill="#95a5a6"/>` +
        `<path d="M7 1.5 v2.5 h2.5" fill-opacity="0.55" fill="#7f8c8d"/></svg>`
      );
    default:
      return letterSvg(tagType);
  }
}

/** Kept for the detail pane coloring. */
export function iconColorFor(tagType: string): string {
  return LETTER_COLORS[tagType] ?? "#909399";
}
