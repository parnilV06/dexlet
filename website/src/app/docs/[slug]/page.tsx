import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { DocsShell } from "@/components/docs/DocsShell";
import { SITE_CONFIG, absoluteUrl } from "@/config/site";
import { ALL_DOC_PAGES, docHref, getDocBySlug } from "@/data/docs";

export const dynamicParams = false;

export function generateStaticParams() {
  return ALL_DOC_PAGES.filter((p) => p.slug !== "").map((page) => ({
    slug: page.slug,
  }));
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const page = getDocBySlug(slug);
  if (!page) return {};

  const url = absoluteUrl(docHref(page.slug));
  return {
    title: page.title,
    description: page.description,
    keywords: page.keywords,
    alternates: { canonical: url },
    openGraph: {
      title: `${page.title} · ${SITE_CONFIG.name} Docs`,
      description: page.description,
      url,
      type: "article",
      images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
    },
    twitter: {
      card: "summary_large_image",
      title: `${page.title} · ${SITE_CONFIG.name} Docs`,
      description: page.description,
      images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
    },
  };
}

export default async function DocSlugPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const page = getDocBySlug(slug);
  if (!page) notFound();

  const url = absoluteUrl(docHref(page.slug));
  const jsonLd = {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "TechArticle",
        headline: page.title,
        description: page.description,
        articleSection: page.category,
        url,
        author: { "@type": "Organization", name: SITE_CONFIG.name },
      },
      {
        "@type": "BreadcrumbList",
        itemListElement: [
          { "@type": "ListItem", position: 1, name: "Home", item: absoluteUrl("/") },
          { "@type": "ListItem", position: 2, name: "Docs", item: absoluteUrl(docHref("")) },
          { "@type": "ListItem", position: 3, name: page.title, item: url },
        ],
      },
    ],
  };

  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
      />
      <DocsShell page={page} />
    </>
  );
}
