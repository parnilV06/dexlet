"use client";

import { ArrowRight } from "lucide-react";
import { SITE_CONFIG } from "@/config/site";
import { RevealOnView } from "./RevealOnView";

interface SpecsSectionProps {
  simulatedHidden: boolean;
  onToggleHotkeyDemo: () => void;
  onPreviewGlide: () => void;
}

export function SpecsSection({
  simulatedHidden,
  onToggleHotkeyDemo,
  onPreviewGlide,
}: SpecsSectionProps) {
  return (
    <section
      id="specs"
      data-section="specs"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto w-full max-w-[1040px] space-y-6">
        <div className="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Engineered in Rust
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Featherlight by design.
            </h2>
          </div>
          <button
            type="button"
            onClick={onPreviewGlide}
            className="btn-ghost flex items-center gap-2 self-start border-[#2AEAB9]/25 px-4 py-2 text-[12.5px] font-medium text-[#CBEFEB] hover:border-[#2AEAB9]/50 sm:self-auto"
          >
            <ArrowRight className="h-3.5 w-3.5 text-[#2AEAB9]" />
            Preview Desktop Glide
          </button>
        </div>

        <div className="grid gap-3.5 sm:grid-cols-2 lg:grid-cols-3">
          <div className="glass-card space-y-1 p-5">
            <div className="tabular text-[28px] font-semibold tracking-[-0.03em] text-[#2AEAB9]">
              {SITE_CONFIG.overlaySizeMb}
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">
              {SITE_CONFIG.overlayBinaryName}
            </div>
            <div className="font-mono-code text-[12px] text-[#8EA3B0]">
              winit + softbuffer + tiny-skia
            </div>
          </div>

          <div className="glass-card space-y-1 p-5">
            <div className="tabular text-[28px] font-semibold tracking-[-0.03em] text-[#E9F5F2]">
              {SITE_CONFIG.uiSizeMb}
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">{SITE_CONFIG.uiBinaryName}</div>
            <div className="font-mono-code text-[12px] text-[#8EA3B0]">
              cpui 0.4.0 &middot; 0 MB when closed
            </div>
          </div>

          <div className="glass-card space-y-1 p-5">
            <div className="tabular text-[28px] font-semibold tracking-[-0.03em] text-[#E9F5F2]">
              0% GPU
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">
              Zero GPU / DirectX / WebView
            </div>
            <div className="text-[12px] text-[#8EA3B0]">
              Pure CPU rendering, zero browser engine
            </div>
          </div>

          <button
            type="button"
            onClick={onToggleHotkeyDemo}
            className="glass-card group cursor-pointer space-y-1 p-5 text-left transition hover:border-[#2AEAB9]/35"
          >
            <div className="flex items-center justify-between">
              <div className="font-mono-code text-[21px] font-semibold tracking-[-0.02em] text-[#CBEFEB]">
                Ctrl+Alt+D
              </div>
              <span
                className={`rounded-full bg-[#2AEAB9]/12 px-2 py-0.5 text-[10.5px] font-medium ${
                  simulatedHidden ? "text-[#8EA3B0]" : "text-[#2AEAB9]"
                }`}
              >
                {simulatedHidden ? "Hidden" : "Visible"}
              </span>
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">Global Toggle Hotkey</div>
            <div className="text-[12px] text-[#8EA3B0]">Click to test tuck-away &amp; summon</div>
          </button>

          <div className="glass-card space-y-1 p-5">
            <div className="tabular text-[28px] font-semibold tracking-[-0.03em] text-[#E9F5F2]">
              {SITE_CONFIG.testCount} Tests
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">
              Zero .unwrap() / .expect()
            </div>
            <div className="text-[12px] text-[#8EA3B0]">
              Multi-monitor rcWork &amp; fullscreen safe
            </div>
          </div>

          <div className="glass-card space-y-1 p-5">
            <div className="tabular text-[26px] font-semibold tracking-[-0.025em] text-[#E9F5F2]">
              SQLite WAL
            </div>
            <div className="text-[13.5px] font-medium text-[#E9F5F2]">100% Local-First Storage</div>
            <div className="text-[12px] text-[#8EA3B0]">
              Zero telemetry, zero network sockets
            </div>
          </div>
        </div>
      </RevealOnView>
    </section>
  );
}
