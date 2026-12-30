"use client";

import { ChevronDown, Download } from "lucide-react";

interface HeroSectionProps {
  beat1Ref: React.RefObject<HTMLDivElement | null>;
  beat2Ref: React.RefObject<HTMLDivElement | null>;
  beat2ActionsRef: React.RefObject<HTMLDivElement | null>;
  scrollCueRef: React.RefObject<HTMLDivElement | null>;
  onOpenDownload: () => void;
}

export function HeroSection({
  beat1Ref,
  beat2Ref,
  beat2ActionsRef,
  scrollCueRef,
  onOpenDownload,
}: HeroSectionProps) {
  return (
    <section id="hero" data-section="hero" className="relative h-[170vh]">
      {/* Subtle proximity snap stops for Beat 1 (top) and Beat 2 (scrolled once) */}
      <div className="snap-section pointer-events-none absolute top-0 left-0 h-px w-px" aria-hidden="true" />
      <div className="snap-section pointer-events-none absolute top-[68vh] left-0 h-px w-px" aria-hidden="true" />

      <div className="sticky top-0 flex h-[100dvh] w-full flex-col items-center justify-center overflow-hidden px-6">
        {/* Rolling Aurora Mint Bottom Fog */}
        <div className="fog-layer" style={{ height: "42%" }} aria-hidden="true">
          <div className="fog-blob b1" style={{ left: "24%", bottom: "-40%", width: "64vw" }} />
          <div className="fog-blob b2" style={{ left: "4%", bottom: "-44%", width: "52vw" }} />
          <div className="fog-blob b3" style={{ right: "0%", bottom: "-42%", width: "48vw" }} />
          <div className="absolute inset-x-0 bottom-0 h-28 bg-gradient-to-t from-[#040d15] via-[#040d15]/55 to-transparent" />
        </div>

        {/* Beat 1: Monumental "Meet Dexlet" layered behind giant centered 3D mascot */}
        <div
          ref={beat1Ref}
          className="hero-beat pointer-events-none absolute inset-x-0 top-[14vh] z-10 flex select-none flex-col items-center px-4 text-center sm:top-[15vh]"
        >
          <h1 className="hero-wordmark whitespace-nowrap">Meet Dexlet</h1>
        </div>

        {/* Beat 2: Clean headline + subtitle + CTAs positioned cleanly ABOVE the mascot hit area.
            Notice: parent stays pointer-events-none, and beat2ActionsRef toggles pointer-events
            in JS strictly when opacity > 0.65 so invisible buttons can NEVER intercept mascot clicks. */}
        <div
          ref={beat2Ref}
          className="hero-beat pointer-events-none absolute inset-x-0 top-[12vh] z-30 flex flex-col items-center px-4 text-center opacity-0 sm:top-[13vh]"
        >
          <h2 className="max-w-[860px] text-[clamp(1.9rem,4.6vw,3.75rem)] font-bold leading-[1.06] tracking-[-0.035em] text-[#E9F5F2]">
            Your quiet Windows companion.
          </h2>
          <p className="mt-2.5 max-w-[580px] text-[14.5px] leading-[1.55] text-[#8EA3B0] sm:text-[16.5px]">
            Focus, tasks, notes, reminders, and screen time&mdash;attached directly to your pet.
            Zero GPU.
          </p>
          <div
            ref={beat2ActionsRef}
            style={{ pointerEvents: "none" }}
            className="mt-4 flex flex-wrap items-center justify-center gap-3"
          >
            <button
              type="button"
              onClick={onOpenDownload}
              className="btn-primary flex items-center gap-2 px-6 py-2.5 text-[13.5px]"
            >
              <Download className="h-3.5 w-3.5" strokeWidth={2.3} />
              Download for Windows 11
            </button>
            <a href="#features" className="btn-ghost px-5 py-2.5 text-[13.5px] font-medium">
              Explore &darr;
            </a>
          </div>
        </div>

        {/* Floor glow centered cleanly under hero mascot */}
        <div className="pointer-events-none absolute bottom-[12vh] left-1/2 -translate-x-1/2">
          <div className="h-[58px] w-[280px] rounded-full bg-[#2AEAB9]/22 blur-2xl" />
          <div className="mx-auto -mt-5 h-[2px] w-[190px] bg-gradient-to-r from-transparent via-[#2AEAB9]/42 to-transparent" />
        </div>

        {/* Whisper-quiet bottom scroll indicator */}
        <div
          ref={scrollCueRef}
          className="pointer-events-none absolute bottom-5 left-1/2 z-20 -translate-x-1/2 transition-opacity duration-300"
        >
          <div className="scroll-cue flex h-7 w-7 items-center justify-center rounded-full border border-[#CBEFEB]/15 bg-[#0A1622]/55 text-[#CBEFEB]/70">
            <ChevronDown className="h-3.5 w-3.5" />
          </div>
        </div>
      </div>
    </section>
  );
}
