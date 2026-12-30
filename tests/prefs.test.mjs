import test from "node:test";
import assert from "node:assert/strict";

const ACCENTS = {
  cyan: { light: { fill: "#00acc1", onFill: "#141414", text: "#00616a" }, dark: { fill: "#4dd0e1", onFill: "#141414", text: "#4dd0e1" } },
  blue: { light: { fill: "#2196f3", onFill: "#141414", text: "#13589d" }, dark: { fill: "#42a5f5", onFill: "#141414", text: "#86c5f9" } },
  teal: { light: { fill: "#008476", onFill: "#ffffff", text: "#006357" }, dark: { fill: "#4db6ac", onFill: "#141414", text: "#83ccc5" } },
  indigo: { light: { fill: "#3f51b5", onFill: "#ffffff", text: "#303f9f" }, dark: { fill: "#7986cb", onFill: "#141414", text: "#b7bee3" } },
  violet: { light: { fill: "#7c4dff", onFill: "#ffffff", text: "#580dff" }, dark: { fill: "#b388ff", onFill: "#141414", text: "#ceb3ff" } },
  rose: { light: { fill: "#e2165b", onFill: "#ffffff", text: "#a9154f" }, dark: { fill: "#f06292", onFill: "#141414", text: "#f7a9c3" } },
  orange: { light: { fill: "#fb8c00", onFill: "#141414", text: "#8f4100" }, dark: { fill: "#ffb74d", onFill: "#141414", text: "#ffb74d" } },
  red: { light: { fill: "#e22521", onFill: "#ffffff", text: "#a72222" }, dark: { fill: "#ef5350", onFill: "#141414", text: "#f7abaa" } },
  green: { light: { fill: "#43a047", onFill: "#141414", text: "#256428" }, dark: { fill: "#66bb6a", onFill: "#141414", text: "#90ce93" } },
  yellow: { light: { fill: "#f9a825", onFill: "#141414", text: "#8a4406" }, dark: { fill: "#fdd835", onFill: "#141414", text: "#fdd835" } },
};

function relativeLuminance(hex) {
  const n = parseInt(hex.slice(1), 16);
  const rgb = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
}

function contrastRatio(hexA, hexB) {
  const a = relativeLuminance(hexA);
  const b = relativeLuminance(hexB);
  const [hi, lo] = a > b ? [a, b] : [b, a];
  return (hi + 0.05) / (lo + 0.05);
}

test("all 10 accents meet WCAG AA (>= 4.5:1) for button labels and text", () => {
  for (const [name, pair] of Object.entries(ACCENTS)) {
    const lightBtn = contrastRatio(pair.light.fill, pair.light.onFill);
    const darkBtn = contrastRatio(pair.dark.fill, pair.dark.onFill);
    const lightText = contrastRatio(pair.light.text, "#eceef1");
    const darkText = contrastRatio(pair.dark.text, "#1e2024");

    assert.ok(lightBtn >= 4.5, `${name} light button contrast too low: ${lightBtn.toFixed(2)}`);
    assert.ok(darkBtn >= 4.5, `${name} dark button contrast too low: ${darkBtn.toFixed(2)}`);
    assert.ok(lightText >= 4.5, `${name} light text contrast too low: ${lightText.toFixed(2)}`);
    assert.ok(darkText >= 4.5, `${name} dark text contrast too low: ${darkText.toFixed(2)}`);
  }
});
