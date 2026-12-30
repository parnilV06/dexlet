export type DocCategory = "User Guide" | "Developer Guide" | "Extending Dexlet";

export type DocBadge = "Stable" | "Planned" | "Roadmap" | "Windows 11" | "Rust 1.89+";

export type DocBlock =
  | { kind: "paragraph"; text: string }
  | { kind: "list"; items: string[]; ordered?: boolean }
  | {
      kind: "callout";
      tone: "info" | "tip" | "warn";
      title: string;
      text: string;
    }
  | {
      kind: "code";
      title?: string;
      language?: "powershell" | "rust" | "sql" | "json" | "text" | "toml" | "yaml";
      code: string;
    }
  | {
      kind: "table";
      headers: string[];
      rows: string[][];
    }
  | {
      kind: "keys";
      items: { keys: string[]; description: string }[];
    }
  | {
      kind: "cards";
      items: { title: string; description: string; href?: string; badge?: DocBadge }[];
    };

export interface DocSection {
  id: string;
  heading: string;
  blocks: DocBlock[];
}

export interface DocPage {
  slug: string; // "" for /docs index
  title: string;
  shortTitle: string;
  description: string;
  category: DocCategory;
  keywords: string[];
  badges?: DocBadge[];
  sections: DocSection[];
}

export interface DocCategoryGroup {
  category: DocCategory;
  description: string;
  pages: DocPage[];
}
