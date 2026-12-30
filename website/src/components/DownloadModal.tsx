"use client";

import { Check, ChevronDown, Copy, Download, Store, X } from "lucide-react";
import Link from "next/link";
import { useEffect, useState } from "react";
import { SITE_CONFIG } from "@/config/site";
import { useToast } from "./Toast";

interface DownloadModalProps {
  open: boolean;
  onClose: () => void;
}

export function DownloadModal({ open, onClose }: DownloadModalProps) {
  const { showToast } = useToast();
  const [sourceOpen, setSourceOpen] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  const handleCopy = async (key: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const ta = document.createElement("textarea");
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
    }
    setCopiedKey(key);
    showToast("Copied to clipboard");
    setTimeout(() => setCopiedKey(null), 1600);
  };

  const handleStoreClick = () => {
    if (SITE_CONFIG.microsoftStoreUrl) {
      window.open(SITE_CONFIG.microsoftStoreUrl, "_blank", "noopener,noreferrer");
    } else {
      showToast("Microsoft Store listing coming soon — configure MICROSOFT_STORE_URL in src/config/site.ts");
    }
  };

  const handleExeClick = () => {
    if (SITE_CONFIG.directExeUrl) {
      window.open(SITE_CONFIG.directExeUrl, "_blank", "noopener,noreferrer");
    } else {
      showToast("Direct .exe link placeholder — configure DIRECT_EXE_URL in src/config/site.ts");
    }
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="download-modal-title"
      aria-hidden={!open}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
      className={`fixed inset-0 z-[80] flex items-center justify-center bg-[#040d15]/72 p-4 backdrop-blur-[10px] transition-opacity duration-200 ${
        open ? "pointer-events-auto opacity-100" : "pointer-events-none opacity-0"
      }`}
    >
      <div
        className={`glass-card relative w-full max-w-[580px] space-y-5 p-6 transition-transform duration-200 sm:p-7 ${
          open ? "translate-y-0 scale-100" : "translate-y-3 scale-[0.97]"
        }`}
      >
        <div className="flex items-start justify-between gap-4">
          <div>
            <h3
              id="download-modal-title"
              className="text-[20px] font-semibold tracking-tight text-[#E9F5F2]"
            >
              Get Dexlet for {SITE_CONFIG.targetOs}
            </h3>
            <p className="mt-1 text-[13px] text-[#8EA3B0]">
              Two standalone stripped binaries ({SITE_CONFIG.combinedSizeMb} combined). Zero GPU,
              zero WebView, zero telemetry.
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close download modal"
            className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-full bg-white/[0.05] text-[#CBEFEB] transition hover:bg-white/[0.12]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {/* Both primary download choices side-by-side */}
        <div className="grid gap-3 sm:grid-cols-2">
          <button
            type="button"
            onClick={handleStoreClick}
            className="flex cursor-pointer flex-col items-start gap-2 rounded-2xl border border-[#CBEFEB]/15 bg-white/[0.035] p-4 text-left transition hover:border-[#2AEAB9]/40 hover:bg-white/[0.06]"
          >
            <div className="flex w-full items-center justify-between">
              <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-[#173247] text-[#CBEFEB]">
                <Store className="h-4 w-4" />
              </span>
              <span className="rounded-full bg-[#CBEFEB]/10 px-2 py-0.5 text-[10.5px] font-medium text-[#CBEFEB]/80">
                {SITE_CONFIG.microsoftStoreUrl ? "Live" : "Coming soon"}
              </span>
            </div>
            <div>
              <div className="text-[14px] font-semibold text-[#E9F5F2]">Microsoft Store</div>
              <div className="mt-0.5 text-[11.5px] text-[#8EA3B0]">
                {SITE_CONFIG.microsoftStoreUrl
                  ? "Automatic updates via Store"
                  : "Coming soon — placeholder link"}
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={handleExeClick}
            className="flex cursor-pointer flex-col items-start gap-2 rounded-2xl border border-[#2AEAB9]/30 bg-[#2AEAB9]/[0.07] p-4 text-left transition hover:border-[#2AEAB9]/60 hover:bg-[#2AEAB9]/[0.12]"
          >
            <div className="flex w-full items-center justify-between">
              <span className="flex h-9 w-9 items-center justify-center rounded-xl bg-[#2AEAB9] text-[#04111B]">
                <Download className="h-4 w-4" strokeWidth={2.4} />
              </span>
              <span className="rounded-full bg-[#2AEAB9]/15 px-2 py-0.5 text-[10.5px] font-medium text-[#2AEAB9]">
                {SITE_CONFIG.directExeUrl ? SITE_CONFIG.displayVersion : "Placeholder"}
              </span>
            </div>
            <div>
              <div className="text-[14px] font-semibold text-[#E9F5F2]">Direct .exe / ZIP</div>
              <div className="mt-0.5 text-[11.5px] text-[#8EA3B0]">
                {SITE_CONFIG.directExeUrl
                  ? "Windows 11 x64 portable binaries"
                  : "Link configured in src/config/site.ts"}
              </div>
            </div>
          </button>
        </div>

        {/* Binary summary strip */}
        <div className="grid gap-2.5 sm:grid-cols-2">
          <div className="rounded-xl border border-white/[0.07] bg-white/[0.025] px-3.5 py-2.5">
            <div className="font-mono-code text-[12px] font-medium text-[#2AEAB9]">
              {SITE_CONFIG.overlayBinaryName}
            </div>
            <div className="tabular mt-0.5 text-[11.5px] text-[#8EA3B0]">
              {SITE_CONFIG.overlaySizeMb} &middot; Resident pet
            </div>
          </div>
          <div className="rounded-xl border border-white/[0.07] bg-white/[0.025] px-3.5 py-2.5">
            <div className="font-mono-code text-[12px] font-medium text-[#CBEFEB]">
              {SITE_CONFIG.uiBinaryName}
            </div>
            <div className="tabular mt-0.5 text-[11.5px] text-[#8EA3B0]">
              {SITE_CONFIG.uiSizeMb} &middot; On-demand popover
            </div>
          </div>
        </div>

        {/* Collapsible Build from Source */}
        <div className="rounded-2xl border border-white/[0.07] bg-[#040d15]/60">
          <button
            type="button"
            onClick={() => setSourceOpen((v) => !v)}
            className="flex w-full cursor-pointer items-center justify-between px-4 py-3 text-left text-[12.5px] font-medium text-[#CBEFEB] transition hover:text-[#2AEAB9]"
          >
            <span>Or build from source (Rust {SITE_CONFIG.msrv})</span>
            <ChevronDown
              className={`h-4 w-4 transition-transform ${sourceOpen ? "rotate-180" : ""}`}
            />
          </button>
          {sourceOpen && (
            <div className="space-y-2.5 border-t border-white/[0.06] p-4 pt-3">
              {[
                { key: "build", cmd: SITE_CONFIG.buildCommand },
                { key: "run", cmd: SITE_CONFIG.runOverlayCommand },
              ].map((row) => (
                <div
                  key={row.key}
                  className="font-mono-code relative overflow-x-auto rounded-xl border border-white/[0.08] bg-[#040d15]/95 p-3 pr-20 text-[11.5px] text-[#CBEFEB]"
                >
                  <button
                    type="button"
                    onClick={() => handleCopy(row.key, row.cmd)}
                    className="absolute right-2 top-2 flex cursor-pointer items-center gap-1 rounded-full border border-white/10 bg-white/[0.06] px-2.5 py-1 font-sans text-[11px] font-medium text-[#CBEFEB] transition hover:bg-white/[0.12]"
                  >
                    {copiedKey === row.key ? (
                      <>
                        <Check className="h-3 w-3 text-[#2AEAB9]" /> Copied
                      </>
                    ) : (
                      <>
                        <Copy className="h-3 w-3" /> Copy
                      </>
                    )}
                  </button>
                  <pre className="m-0 whitespace-pre-wrap break-all">{row.cmd}</pre>
                </div>
              ))}
              <Link
                href="/docs/building-from-source/"
                onClick={onClose}
                className="inline-block text-[12px] font-medium text-[#2AEAB9] hover:underline"
              >
                Read the full build guide &rarr;
              </Link>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
