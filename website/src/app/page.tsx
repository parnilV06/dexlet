import type { Metadata } from "next";
import { LandingPage } from "@/components/landing/LandingPage";
import { SITE_CONFIG, absoluteUrl } from "@/config/site";

export const metadata: Metadata = {
  title: "Dexlet — Your desk, quietly alive",
  description: SITE_CONFIG.description,
  alternates: {
    canonical: absoluteUrl("/"),
  },
  openGraph: {
    title: "Dexlet — Your desk, quietly alive",
    description: SITE_CONFIG.description,
    url: absoluteUrl("/"),
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
  twitter: {
    card: "summary_large_image",
    title: "Dexlet — Your desk, quietly alive",
    description: SITE_CONFIG.description,
    images: [absoluteUrl(SITE_CONFIG.ogImagePath)],
  },
};

const jsonLd = {
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: SITE_CONFIG.name,
  description: SITE_CONFIG.description,
  operatingSystem: "Windows 11",
  applicationCategory: "UtilitiesApplication",
  softwareVersion: SITE_CONFIG.displayVersion,
  url: absoluteUrl("/"),
  offers: {
    "@type": "Offer",
    price: "0",
    priceCurrency: "USD",
  },
};

export default function HomePage() {
  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
      />
      <LandingPage />
    </>
  );
}
