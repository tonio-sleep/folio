/**
 * Pure theme, design, accent palette, and cover URL proxy helpers.
 */
import type { AccentName, DesignStyle, Settings, SourceId, ThemeMode } from "./types";

export const THEME_MODES: readonly ThemeMode[] = ["system", "dark", "light"];
export const DESIGN_STYLES: readonly DesignStyle[] = ["glass", "neumorphic"];

export interface AccentShades {
  accent: string;
  fill: string;
  onFill: string;
  text: string;
}

export const ACCENTS: Record<AccentName, { light: AccentShades; dark: AccentShades }> = {
  cyan: {
    light: { accent: "#00acc1", fill: "#00acc1", onFill: "#141414", text: "#00616a" },
    dark: { accent: "#4dd0e1", fill: "#4dd0e1", onFill: "#141414", text: "#4dd0e1" },
  },
  blue: {
    light: { accent: "#2196f3", fill: "#2196f3", onFill: "#141414", text: "#13589d" },
    dark: { accent: "#42a5f5", fill: "#42a5f5", onFill: "#141414", text: "#86c5f9" },
  },
  teal: {
    light: { accent: "#00897b", fill: "#008476", onFill: "#ffffff", text: "#006357" },
    dark: { accent: "#4db6ac", fill: "#4db6ac", onFill: "#141414", text: "#83ccc5" },
  },
  indigo: {
    light: { accent: "#3f51b5", fill: "#3f51b5", onFill: "#ffffff", text: "#303f9f" },
    dark: { accent: "#7986cb", fill: "#7986cb", onFill: "#141414", text: "#b7bee3" },
  },
  violet: {
    light: { accent: "#7c4dff", fill: "#7c4dff", onFill: "#ffffff", text: "#580dff" },
    dark: { accent: "#b388ff", fill: "#b388ff", onFill: "#141414", text: "#ceb3ff" },
  },
  rose: {
    light: { accent: "#e91e63", fill: "#e2165b", onFill: "#ffffff", text: "#a9154f" },
    dark: { accent: "#f06292", fill: "#f06292", onFill: "#141414", text: "#f7a9c3" },
  },
  orange: {
    light: { accent: "#fb8c00", fill: "#fb8c00", onFill: "#141414", text: "#8f4100" },
    dark: { accent: "#ffb74d", fill: "#ffb74d", onFill: "#141414", text: "#ffb74d" },
  },
  red: {
    light: { accent: "#e53935", fill: "#e22521", onFill: "#ffffff", text: "#a72222" },
    dark: { accent: "#ef5350", fill: "#ef5350", onFill: "#141414", text: "#f7abaa" },
  },
  green: {
    light: { accent: "#43a047", fill: "#43a047", onFill: "#141414", text: "#256428" },
    dark: { accent: "#66bb6a", fill: "#66bb6a", onFill: "#141414", text: "#90ce93" },
  },
  yellow: {
    light: { accent: "#f9a825", fill: "#f9a825", onFill: "#141414", text: "#8a4406" },
    dark: { accent: "#fdd835", fill: "#fdd835", onFill: "#141414", text: "#fdd835" },
  },
};

export const ACCENT_ORDER: readonly AccentName[] = [
  "cyan",
  "blue",
  "teal",
  "indigo",
  "violet",
  "rose",
  "orange",
  "red",
  "green",
  "yellow",
];

export const DEFAULT_ENABLED_SOURCES: SourceId[] = [
  "gutenberg",
  "open-library",
  "internet-archive",
  "standard-ebooks",
  "manga-dex",
  "arxiv",
];

export const DEFAULT_SETTINGS: Settings = {
  theme: "dark",
  design: "glass",
  accent: "cyan",
  downloadDir: "~/Downloads/Folio",
  mangaLang: "en",
  dataSaver: false,
  readerMode: "single",
  readerRtl: false,
  invertReaderArrows: false,
  enabledSources: [...DEFAULT_ENABLED_SOURCES],
  opdsFeeds: [],
  volumeDownloadMode: "folder",
  organizeSubfolders: true,
  deduplicateChapters: true,
  contentRatings: ["safe", "suggestive"],
};

export function resolveTheme(mode: ThemeMode, systemPrefersDark: boolean): "dark" | "light" {
  if (mode === "system") return systemPrefersDark ? "dark" : "light";
  return mode;
}

export function applyLook(settings: Settings): void {
  if (typeof document === "undefined") return;
  const prefersDark =
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-color-scheme: dark)").matches;
  const resolved = resolveTheme(settings.theme, prefersDark);
  const root = document.documentElement;
  root.setAttribute("data-theme", resolved);
  root.setAttribute("data-style", settings.design);

  const palette = ACCENTS[settings.accent] ?? ACCENTS.cyan;
  const shades = palette[resolved];
  root.style.setProperty("--accent", shades.accent);
  root.style.setProperty("--accent-fill", shades.fill);
  root.style.setProperty("--on-accent", shades.onFill);
  root.style.setProperty("--accent-text", shades.text);
}

/**
 * Routes remote cover images through Folio's disk-cached custom URI scheme (`folio-img://`)
 * inside Tauri desktop, or through Vite's `/api/proxy` in browser preview so MangaDex,
 * Open Library, Gutenberg, and Archive covers load reliably with zero Referer errors.
 */
export function resolveCoverUrl(rawUrl: string | null | undefined): string | null {
  if (!rawUrl) return null;
  if (rawUrl.startsWith("data:") || rawUrl.startsWith("/api/proxy") || rawUrl.includes("folio-img")) {
    return rawUrl;
  }
  if (!/^https?:\/\//i.test(rawUrl)) return rawUrl;

  if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
    const isWindows = navigator.userAgent.toLowerCase().includes("windows");
    const base = isWindows ? "http://folio-img.localhost/" : "folio-img://localhost/";
    return `${base}?url=${encodeURIComponent(rawUrl)}`;
  }

  return `/api/proxy?url=${encodeURIComponent(rawUrl)}`;
}

export function formatNumber(n: number | null | undefined): string {
  if (n == null) return "";
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}

export function sourceLabel(id: SourceId): string {
  switch (id) {
    case "gutenberg":
      return "Gutenberg";
    case "open-library":
      return "Open Library";
    case "internet-archive":
      return "Archive";
    case "standard-ebooks":
      return "Standard Ebooks";
    case "manga-dex":
      return "MangaDex";
    case "arxiv":
      return "arXiv";
    case "opds":
      return "OPDS";
  }
}
