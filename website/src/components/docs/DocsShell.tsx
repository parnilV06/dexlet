"use client";

import { ChevronDown, Menu, Search, X } from "lucide-react";
import Link from "next/link";
import { useEffect, useMemo, useState } from "react";
import { DexletMark } from "@/components/DexletMark";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { DOC_CATEGORIES, docHref } from "@/data/docs";
import type { DocPage } from "@/data/docs/types";
import { DocArticle } from "./DocArticle";

export function DocsShell({ page }: { page: DocPage }) {
  const [query, setQuery] = useState("");
  const [mobileOpen, setMobileOpen] = useState(false);
  const [collapsedGroups, setCollapsedGroups] = useState<Record<string, boolean>>({});
  const [activeHeading, setActiveHeading] = useState<string>(page.sections[0]?.id ?? "");

  // Instant client-side search across title, description, and keywords
  const filteredCategories = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return DOC_CATEGORIES;
    return DOC_CATEGORIES.map((group) => ({
      ...group,
      pages: group.pages.filter((p) => {
        const hay = `${p.title} ${p.shortTitle} ${p.description} ${p.keywords.join(" ")}`.toLowerCase();
        return hay.includes(q);
      }),
    })).filter((g) => g.pages.length > 0);
  }, [query]);

  // Right sticky TOC IntersectionObserver
  useEffect(() => {
    const ids = page.sections.map((s) => s.id);
    if (ids.length === 0) return;

    const elements = ids
      .map((id) => document.getElementById(id))
      .filter((el): el is HTMLElement => Boolean(el));

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((e) => e.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible[0]?.target.id) {
          setActiveHeading(visible[0].target.id);
        }
      },
      { rootMargin: "-90px 0px -65% 0px", threshold: 0 },
    );

    elements.forEach((el) => observer.observe(el));
    return () => observer.disconnect();
  }, [page]);

  const toggleGroup = (category: string) => {
    setCollapsedGroups((prev) => ({ ...prev, [category]: !prev[category] }));
  };

  const renderSidebarNav = () => (
    <div className="space-y-5">
      <div className="flex items-center gap-2 px-1">
        <DexletMark size={18} />
        <span className="text-[13px] font-semibold text-[#E9F5F2]">Dexlet Docs</span>
      </div>

      {/* Instant client-side search */}
      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-[#8EA3B0]" />
        <input
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search docs..."
          aria-label="Search documentation"
          className="w-full rounded-xl border border-white/[0.09] bg-[#040e17]/80 py-2 pl-8 pr-3 text-[12.5px] text-[#E9F5F2] placeholder:text-[#8EA3B0]/70 focus:border-[#2AEAB9]/45 focus:outline-none"
        />
      </div>

      {/* Category groups */}
      <nav aria-label="Documentation sidebar" className="space-y-4">
        {filteredCategories.length === 0 ? (
          <p className="px-2 text-[12.5px] text-[#8EA3B0]">No pages match &ldquo;{query}&rdquo;.</p>
        ) : (
          filteredCategories.map((group) => {
            const isCollapsed = Boolean(collapsedGroups[group.category]) && !query.trim();
            return (
              <div key={group.category} className="space-y-1">
                <button
                  type="button"
                  onClick={() => toggleGroup(group.category)}
                  className="flex w-full cursor-pointer items-center justify-between px-2 py-1 text-[11px] font-semibold uppercase tracking-[0.12em] text-[#8EA3B0] transition hover:text-[#CBEFEB]"
                >
                  <span>{group.category}</span>
                  <ChevronDown
                    className={`h-3.5 w-3.5 transition-transform ${isCollapsed ? "-rotate-90" : ""}`}
                  />
                </button>
                {!isCollapsed && (
                  <ul className="space-y-0.5">
                    {group.pages.map((p) => {
                      const active = p.slug === page.slug;
                      return (
                        <li key={p.slug || "index"}>
                          <Link
                            href={docHref(p.slug)}
                            onClick={() => setMobileOpen(false)}
                            className={`flex items-center justify-between rounded-xl px-2.5 py-1.5 text-[13px] transition ${
                              active
                                ? "bg-[#173247]/80 font-medium text-[#2AEAB9]"
                                : "text-[#9FB3BF] hover:bg-white/[0.04] hover:text-[#E9F5F2]"
                            }`}
                          >
                            <span className="truncate">{p.shortTitle}</span>
                            {p.badges?.includes("Planned") && (
                              <span className="ml-2 shrink-0 rounded-full bg-amber-300/[0.08] px-1.5 py-0.5 text-[9.5px] font-medium text-amber-200/85">
                                Plan
                              </span>
                            )}
                          </Link>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </div>
            );
          })
        )}
      </nav>
    </div>
  );

  return (
    <>
      <div className="docs-ambient-bg" aria-hidden="true" />
      <div className="grain-overlay" aria-hidden="true" />
      <Navbar />

      {/* Mobile Docs Drawer Trigger */}
      <div className="fixed bottom-5 right-5 z-40 lg:hidden">
        <button
          type="button"
          onClick={() => setMobileOpen(true)}
          aria-label="Open docs menu"
          className="glass-pill flex cursor-pointer items-center gap-2 border-[#2AEAB9]/30 px-4 py-2.5 text-[13px] font-medium text-[#CBEFEB]"
        >
          <Menu className="h-4 w-4 text-[#2AEAB9]" />
          Menu
        </button>
      </div>

      {/* Mobile Drawer Overlay */}
      {mobileOpen && (
        <div
          className="fixed inset-0 z-50 flex bg-[#040d15]/75 backdrop-blur-sm lg:hidden"
          onClick={(e) => {
            if (e.target === e.currentTarget) setMobileOpen(false);
          }}
        >
          <div className="glass-card relative m-3 flex h-[calc(100vh-24px)] w-[290px] flex-col overflow-y-auto p-5">
            <button
              type="button"
              onClick={() => setMobileOpen(false)}
              aria-label="Close docs menu"
              className="absolute right-3 top-3 flex h-7 w-7 cursor-pointer items-center justify-center rounded-full bg-white/[0.06] text-[#CBEFEB]"
            >
              <X className="h-4 w-4" />
            </button>
            <div className="pt-2">{renderSidebarNav()}</div>
          </div>
        </div>
      )}

      {/* Main 3-Column Docs Shell */}
      <div className="relative z-10 mx-auto max-w-[1380px] px-5 pb-12 pt-28 sm:px-6 lg:px-8">
        <div className="grid gap-10 lg:grid-cols-[248px_minmax(0,1fr)] xl:grid-cols-[248px_minmax(0,1fr)_210px]">
          {/* Left Sticky Sidebar */}
          <aside className="hidden lg:block">
            <div className="glass-card sticky top-24 max-h-[calc(100vh-116px)] overflow-y-auto p-4">
              {renderSidebarNav()}
            </div>
          </aside>

          {/* Center Reading Column */}
          <main className="min-w-0">
            <DocArticle page={page} />
            <Footer />
          </main>

          {/* Right Sticky "On this page" TOC */}
          <aside className="hidden xl:block">
            <div className="sticky top-24 space-y-3 pl-2">
              <div className="text-[11px] font-semibold uppercase tracking-[0.12em] text-[#8EA3B0]">
                On this page
              </div>
              <ul className="space-y-1.5 border-l border-white/[0.08] pl-3">
                {page.sections.map((s) => {
                  const active = activeHeading === s.id;
                  return (
                    <li key={s.id}>
                      <a
                        href={`#${s.id}`}
                        className={`block text-[12.5px] leading-snug transition ${
                          active
                            ? "font-medium text-[#2AEAB9]"
                            : "text-[#8EA3B0] hover:text-[#CBEFEB]"
                        }`}
                      >
                        {s.heading}
                      </a>
                    </li>
                  );
                })}
              </ul>
            </div>
          </aside>
        </div>
      </div>
    </>
  );
}
