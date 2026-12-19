// Syntax highlighting with Shiki (the same engine as VS Code). Languages load on first use.

import { createHighlighter, type BundledLanguage, type ThemedToken } from "shiki";

const THEME = "github-dark-default";

const LANGUAGE_BY_EXTENSION: Record<string, BundledLanguage> = {
  java: "java", kt: "kotlin", scala: "scala", groovy: "groovy", gradle: "groovy",
  ts: "typescript", tsx: "tsx", js: "javascript", jsx: "jsx", mjs: "javascript",
  rs: "rust", go: "go", py: "python", rb: "ruby", php: "php", cs: "csharp",
  c: "c", h: "c", cpp: "cpp", cc: "cpp", hpp: "cpp", swift: "swift",
  json: "json", yml: "yaml", yaml: "yaml", toml: "toml", xml: "xml", md: "markdown",
  html: "html", css: "css", scss: "scss", sql: "sql", sh: "shellscript",
};

const highlighter = createHighlighter({ themes: [THEME], langs: [] });

/** Colour the lines of a file: one list of tokens per line. */
export async function highlight(lines: string[], file: string): Promise<ThemedToken[][]> {
  const language = LANGUAGE_BY_EXTENSION[file.split(".").pop() ?? ""];
  const shiki = await highlighter;
  if (language) await shiki.loadLanguage(language);
  return shiki.codeToTokens(lines.join("\n"), { lang: language ?? "text", theme: THEME }).tokens;
}
