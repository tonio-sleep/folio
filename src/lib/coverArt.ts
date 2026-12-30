/**
 * Deterministic editorial SVG cover-art generator used for items without cover
 * images (such as arXiv papers) or graceful instant fallback when a remote cover
 * fails to load. Guarantees crisp, gallery-grade book & manga plates.
 */
import type { CatalogItem } from "./types";

const PALETTES: readonly [string, string, string, string][] = [
  ["#0f2027", "#203a43", "#2c5364", "#4dd0e1"],
  ["#1a1f2e", "#2b3550", "#3a4a6e", "#82b1ff"],
  ["#1c2621", "#2b4238", "#3a6152", "#69f0ae"],
  ["#291d1a", "#4a3026", "#6c4534", "#ffb74d"],
  ["#241c24", "#3d2a3d", "#5c3c5a", "#f48fb1"],
  ["#1a242b", "#263b47", "#365666", "#80deea"],
  ["#25211a", "#423a29", "#63563a", "#ffd54f"],
  ["#1e2329", "#313b45", "#485664", "#90caf9"],
];

function hashString(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return Math.abs(h);
}

function escapeXml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

function wrapTitle(title: string, maxChars = 16, maxLines = 4): string[] {
  const words = title.split(/\s+/).filter(Boolean);
  const lines: string[] = [];
  let current = "";

  for (const w of words) {
    const next = current ? `${current} ${w}` : w;
    if (next.length <= maxChars) {
      current = next;
    } else {
      if (current) lines.push(current);
      current = w.length > maxChars ? `${w.slice(0, maxChars - 1)}…` : w;
      if (lines.length === maxLines - 1) break;
    }
  }
  if (current && lines.length < maxLines) lines.push(current);
  return lines;
}

export function generateCoverDataUri(item: Pick<CatalogItem, "id" | "title" | "authors" | "kind" | "year">): string {
  const h = hashString(`${item.id}:${item.title}`);
  const [c1, c2, c3, accent] = PALETTES[h % PALETTES.length];
  const lines = wrapTitle(item.title, 15, 4);
  const author = escapeXml((item.authors[0] || "Open Edition").slice(0, 26));
  const kindBadge = item.kind === "manga" ? "MANGA" : item.kind === "paper" ? "PAPER" : "EDITION";
  const yearLabel = item.year ? String(item.year) : "";
  const circleX = 180 + (h % 140);
  const circleY = 240 + ((h >> 4) % 140);

  // Subtle mountain / wave silhouette echoing Lumina's clean geometric gallery art
  const y1 = 355 + (h % 35);
  const y2 = 388 + ((h >> 3) % 30);

  const titleSvg = lines
    .map(
      (line, idx) =>
        `<text x="32" y="${128 + idx * 34}" fill="#f5f7fa" font-family="Inter, Segoe UI, system-ui, sans-serif" font-size="26" font-weight="700" letter-spacing="-0.02em">${escapeXml(line)}</text>`,
    )
    .join("");

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 480" width="320" height="480">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0.85" y2="1">
      <stop offset="0%" stop-color="${c1}"/>
      <stop offset="55%" stop-color="${c2}"/>
      <stop offset="100%" stop-color="${c3}"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="${accent}" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="${accent}" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="320" height="480" fill="url(#bg)"/>
  <circle cx="${circleX}" cy="${circleY}" r="130" fill="url(#glow)"/>
  <circle cx="${circleX}" cy="${circleY}" r="22" fill="#ffffff" fill-opacity="0.16"/>
  <path d="M0 ${y1} L78 ${y1 - 32} L152 ${y1 + 8} L238 ${y1 - 24} L320 ${y1 + 10} L320 480 L0 480 Z" fill="${c1}" fill-opacity="0.52"/>
  <path d="M0 ${y2} L96 ${y2 - 22} L190 ${y2 + 12} L274 ${y2 - 18} L320 ${y2 + 6} L320 480 L0 480 Z" fill="${c1}" fill-opacity="0.82"/>
  <rect x="32" y="34" width="76" height="22" rx="11" fill="#ffffff" fill-opacity="0.12"/>
  <text x="70" y="49" text-anchor="middle" fill="${accent}" font-family="Inter, Segoe UI, system-ui, sans-serif" font-size="10" font-weight="700" letter-spacing="0.1em">${kindBadge}</text>
  ${yearLabel ? `<text x="242" y="49" text-anchor="end" fill="#ffffff" fill-opacity="0.58" font-family="Inter, Segoe UI, system-ui, sans-serif" font-size="11" font-weight="600">${yearLabel}</text>` : ""}
  <line x1="32" y1="84" x2="88" y2="84" stroke="${accent}" stroke-width="2.5" stroke-linecap="round"/>
  ${titleSvg}
  <text x="32" y="394" fill="#ffffff" fill-opacity="0.88" font-family="Inter, Segoe UI, system-ui, sans-serif" font-size="13.5" font-weight="500">${author}</text>
  <rect x="0" y="0" width="8" height="480" fill="#000000" fill-opacity="0.22"/>
</svg>`;

  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}
