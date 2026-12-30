"use client";

import { Download, Store } from "lucide-react";
import Link from "next/link";
import { Footer } from "@/components/Footer";
import { useToast } from "@/components/Toast";
import { SITE_CONFIG } from "@/config/site";

export function DownloadCtaSection({ onOpenDownload }: { onOpenDownload: () => void }) {
  const { showToast } = useToast();

  const handleStoreClick = () => {
    if (SITE_CONFIG.microsoftStoreUrl) {
      window.open(SITE_CONFIG.microsoftStoreUrl, "_blank", "noopener,noreferrer");
    } else {
      showToast("Microsoft Store listing coming soon — placeholder link in src/config/site.ts");
    }
  };

  return (
    <section
      id="download"
      data-section="download"
      className="snap-section relative flex min-h-[100dvh] flex-col items-center justify-between overflow-hidden px-6 pb-6 pt-20 lg:h-[100dvh]"
    >
      <div className="fog-layer" style={{ height: "52%" }} aria-hidden="true">
        <div className="fog-blob b1" style={{ left: "22%", bottom: "-44%", width: "56vw" }} />
        <div className="fog-blob b3" style={{ right: "12%", bottom: "-48%" }} />
        <div className="absolute inset-x-0 bottom-0 h-24 bg-gradient-to-t from-[#040d15] to-transparent" />
      </div>

      <div className="relative z-10 my-auto flex max-w-[760px] flex-col items-center space-y-4 text-center">
        <div id="anchor-download" className="flex h-[180px] w-full items-center justify-center sm:h-[200px]" />

        <h2 className="text-[32px] font-semibold leading-[1.06] tracking-[-0.035em] text-[#E9F5F2] sm:text-[44px]">
          Ready for your desktop.
        </h2>

        <p className="tabular max-w-[480px] text-[15px] text-[#8EA3B0]">
          {SITE_CONFIG.targetOs} &middot; {SITE_CONFIG.combinedSizeMb} combined &middot; 100%
          local-first
        </p>

        <div className="flex flex-wrap items-center justify-center gap-3 pt-1">
          <button
            type="button"
            onClick={onOpenDownload}
            className="btn-primary flex items-center gap-2 px-6 py-2.5 text-[14px]"
          >
            <Download className="h-4 w-4" strokeWidth={2.3} />
            Direct .exe Download
          </button>
          <button
            type="button"
            onClick={handleStoreClick}
            className="btn-ghost flex items-center gap-2 px-6 py-2.5 text-[14px] font-medium"
          >
            <Store className="h-4 w-4 text-[#CBEFEB]" />
            Microsoft Store
          </button>
        </div>

        <p className="text-[12.5px] text-[#8EA3B0]">
          Prefer compiling yourself?{" "}
          <Link href="/docs/building-from-source/" className="text-[#2AEAB9] hover:underline">
            Build from source &rarr;
          </Link>
        </p>
      </div>

      <Footer />
    </section>
  );
}
