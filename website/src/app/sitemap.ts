import type { MetadataRoute } from "next";
import { absoluteUrl } from "@/config/site";
import { ALL_DOC_PAGES, docHref } from "@/data/docs";

export const dynamic = "force-static";

export default function sitemap(): MetadataRoute.Sitemap {
  const now = new Date();
  return [
    {
      url: absoluteUrl("/"),
      lastModified: now,
      changeFrequency: "weekly",
      priority: 1,
    },
    {
      url: absoluteUrl("/privacy/"),
      lastModified: now,
      changeFrequency: "yearly",
      priority: 0.5,
    },
    ...ALL_DOC_PAGES.map((page) => ({
      url: absoluteUrl(docHref(page.slug)),
      lastModified: now,
      changeFrequency: "monthly" as const,
      priority: page.slug === "" ? 0.9 : 0.75,
    })),
  ];
}
