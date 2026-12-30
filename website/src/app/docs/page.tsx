import type { Metadata } from "next";
import { DocsShell } from "@/components/docs/DocsShell";
import { SITE_CONFIG, absoluteUrl } from "@/config/site";
import { docHref, getDocBySlug } from "@/data/docs";

const PAGE = getDocBySlug("")!;

export const metadata: Metadata = {
  title: PAGE.title,
  description: PAGE.description,
  keywords: PAGE.keywords,
  alternates: {
    canonical: absoluteUrl(docHref("")),
  },
  openGraph: {
    title: `${PAGE.title} · ${SITE_CONFIG.name}`,
    description: PAGE.description,
    url: absoluteUrl(docHref("")),
    type: "article",
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
  twitter: {
    card: "summary_large_image",
    title: `${PAGE.title} · ${SITE_CONFIG.name}`,
    description: PAGE.description,
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
};

const jsonLd = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      headline: PAGE.title,
      description: PAGE.description,
      url: absoluteUrl(docHref("")),
      author: { "@type": "Organization", name: SITE_CONFIG.name },
    },
    {
      "@type": "BreadcrumbList",
      itemListElement: [
        { "@type": "ListItem", position: 1, name: "Home", item: absoluteUrl("/") },
        { "@type": "ListItem", position: 2, name: "Docs", item: absoluteUrl(docHref("")) },
      ],
    },
  ],
};

export default function DocsIndexPage() {
  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
      />
      <DocsShell page={PAGE} />
    </>
  );
}
