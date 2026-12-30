import { ArrowLeft, ArrowRight, ChevronRight } from "lucide-react";
import Link from "next/link";
import { docHref, getPrevNextDocs } from "@/data/docs";
import type { DocPage } from "@/data/docs/types";
import { Badge, renderDocBlock } from "./DocBlocks";

export function DocArticle({ page }: { page: DocPage }) {
  const { prev, next } = getPrevNextDocs(page.slug);

  return (
    <article className="min-w-0 max-w-[780px] space-y-10">
      {/* Breadcrumb */}
      <nav aria-label="Breadcrumb" className="flex flex-wrap items-center gap-1.5 text-[12.5px] text-[#8EA3B0]">
        <Link href="/docs/" className="transition hover:text-[#CBEFEB]">
          Docs
        </Link>
        <ChevronRight className="h-3.5 w-3.5 opacity-60" />
        <span>{page.category}</span>
        {page.slug !== "" && (
          <>
            <ChevronRight className="h-3.5 w-3.5 opacity-60" />
            <span className="text-[#CBEFEB]">{page.shortTitle}</span>
          </>
        )}
      </nav>

      {/* Header */}
      <header className="space-y-3 border-b border-white/[0.08] pb-7">
        {page.badges && page.badges.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {page.badges.map((b) => (
              <Badge key={b} label={b} />
            ))}
          </div>
        )}
        <h1 className="text-[32px] font-bold leading-[1.12] tracking-[-0.03em] text-[#E9F5F2] sm:text-[40px]">
          {page.title}
        </h1>
        <p className="text-[15.5px] leading-[1.6] text-[#8EA3B0]">{page.description}</p>
      </header>

      {/* Sections */}
      <div className="space-y-11">
        {page.sections.map((section) => (
          <section key={section.id} id={section.id} className="scroll-mt-24 space-y-4">
            <h2 className="text-[21px] font-semibold tracking-[-0.02em] text-[#E9F5F2] sm:text-[23px]">
              <a href={`#${section.id}`} className="group inline-flex items-center gap-2 hover:text-[#2AEAB9] transition">
                {section.heading}
                <span className="text-[15px] text-[#2AEAB9] opacity-0 transition group-hover:opacity-60">
                  #
                </span>
              </a>
            </h2>
            <div className="space-y-4">
              {section.blocks.map((block, idx) => renderDocBlock(block, idx))}
            </div>
          </section>
        ))}
      </div>

      {/* Prev / Next Navigation Cards */}
      <nav
        aria-label="Previous and next documentation pages"
        className="grid gap-3 border-t border-white/[0.08] pt-8 sm:grid-cols-2"
      >
        {prev ? (
          <Link
            href={docHref(prev.slug)}
            className="glass-card group flex flex-col gap-1 p-4 transition hover:border-[#2AEAB9]/35"
          >
            <span className="flex items-center gap-1.5 text-[11.5px] text-[#8EA3B0]">
              <ArrowLeft className="h-3.5 w-3.5 transition-transform group-hover:-translate-x-0.5" />
              Previous
            </span>
            <span className="text-[14.5px] font-semibold text-[#E9F5F2] group-hover:text-[#2AEAB9]">
              {prev.title}
            </span>
          </Link>
        ) : (
          <div />
        )}
        {next ? (
          <Link
            href={docHref(next.slug)}
            className="glass-card group flex flex-col items-end gap-1 p-4 text-right transition hover:border-[#2AEAB9]/35"
          >
            <span className="flex items-center gap-1.5 text-[11.5px] text-[#8EA3B0]">
              Next
              <ArrowRight className="h-3.5 w-3.5 transition-transform group-hover:translate-x-0.5" />
            </span>
            <span className="text-[14.5px] font-semibold text-[#E9F5F2] group-hover:text-[#2AEAB9]">
              {next.title}
            </span>
          </Link>
        ) : (
          <div />
        )}
      </nav>
    </article>
  );
}
