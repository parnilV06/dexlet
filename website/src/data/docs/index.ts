import { DEVELOPER_GUIDE_PAGES } from "./developer-guide";
import { EXTENDING_PAGES } from "./extending";
import type { DocCategoryGroup, DocPage } from "./types";
import { USER_GUIDE_PAGES } from "./user-guide";

export const DOC_CATEGORIES: DocCategoryGroup[] = [
  {
    category: "User Guide",
    description: "Install, master daily workflows, hotkeys, and local privacy settings.",
    pages: USER_GUIDE_PAGES,
  },
  {
    category: "Developer Guide",
    description: "Architecture, dual-pipe IPC, SQLite WAL schema, and building from source.",
    pages: DEVELOPER_GUIDE_PAGES,
  },
  {
    category: "Extending Dexlet",
    description: "Planned roadmap for community skins, themes, moods, and custom panels.",
    pages: EXTENDING_PAGES,
  },
];

export const ALL_DOC_PAGES: DocPage[] = DOC_CATEGORIES.flatMap((group) => group.pages);

export function docHref(slug: string): string {
  return slug ? `/docs/${slug}/` : "/docs/";
}

export function getDocBySlug(slug: string): DocPage | undefined {
  return ALL_DOC_PAGES.find((p) => p.slug === slug);
}

export function getPrevNextDocs(slug: string): { prev: DocPage | null; next: DocPage | null } {
  const index = ALL_DOC_PAGES.findIndex((p) => p.slug === slug);
  if (index === -1) return { prev: null, next: null };
  return {
    prev: index > 0 ? ALL_DOC_PAGES[index - 1] : null,
    next: index < ALL_DOC_PAGES.length - 1 ? ALL_DOC_PAGES[index + 1] : null,
  };
}
