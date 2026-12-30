"use client";

import { ChevronDown, Download } from "lucide-react";
import { forwardRef } from "react";

interface HeroSectionProps {
  beat1Ref: React.RefObject<HTMLDivElement | null>;
  beat2Ref: React.RefObject<HTMLDivElement | null>;
  scrollCueRef: React.RefObject<HTMLDivElement | null>;
  onOpenDownload: () => void;
}

export const HeroSection = forwardRef<HTMLElement, HeroSectionProps>(function HeroSection(
  { beat1Ref, beat2Ref, scrollCueRef, onOpenDownload },
  ref,
) {
  return (
    <section id="hero" ref={ref} data-section="hero" className="relative h-[230vh]">
      <div className="sticky top-0 flex h-screen w-full flex-col items-center justify-center overflow-hidden px-6">
        {/* Rolling Aurora Mint Bottom Fog */}
        <div className="fog-layer" style={{ height: "44%" }} aria-hidden="true">
          <div className="fog-blob b1" style={{ left: "24%", bottom: "-40%", width: "64vw" }} />
          <div className="fog-blob b2" style={{ left: "4%", bottom: "-44%", width: "52vw" }} />
          <div className="fog-blob b3" style={{ right: "0%", bottom: "-42%", width: "48vw" }} />
          <div className="absolute inset-x-0 bottom-0 h-32 bg-gradient-to-t from-[#040d15] via-[#040d15]/55 to-transparent" />
        </div>

        {/* Beat 1: Monumental "Meet Dexlet" layered behind/above giant centered 3D mascot */}
        <div
          ref={beat1Ref}
          className="hero-beat pointer-events-none absolute inset-x-0 top-[14vh] z-10 flex select-none flex-col items-center px-4 text-center sm:top-[15vh]"
        >
          <h1 className="hero-wordmark whitespace-nowrap">Meet Dexlet</h1>
        </div>

        {/* Beat 2: Clean single-line description + subtle actions */}
        <div
          ref={beat2Ref}
          className="hero-beat pointer-events-none absolute inset-x-0 top-[15vh] z-30 flex flex-col items-center px-4 text-center opacity-0 sm:top-[17vh]"
        >
          <h2 className="max-w-[920px] text-[clamp(2rem,5.2vw,4.25rem)] font-bold leading-[1.06] tracking-[-0.035em] text-[#E9F5F2]">
            Your quiet Windows companion.
          </h2>
          <p className="mt-3 max-w-[600px] text-[15px] leading-[1.55] text-[#8EA3B0] sm:text-[17px]">
            Focus, tasks, notes, reminders, and screen time&mdash;attached directly to your pet.
            Zero GPU.
          </p>
          <div className="pointer-events-auto mt-5 flex flex-wrap items-center justify-center gap-3">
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

        {/* Centered Hero Mascot Anchor Slot */}
        <div
          id="anchor-hero"
          className="pointer-events-none relative mt-[18vh] flex h-[360px] w-full max-w-[460px] items-end justify-center sm:mt-[20vh] sm:h-[420px]"
        >
          <div className="absolute bottom-6 left-1/2 h-[68px] w-[320px] -translate-x-1/2 rounded-full bg-[#2AEAB9]/22 blur-2xl" />
          <div className="absolute bottom-11 left-1/2 h-[2px] w-[230px] -translate-x-1/2 bg-gradient-to-r from-transparent via-[#2AEAB9]/40 to-transparent" />
        </div>

        {/* Whisper-quiet bottom scroll indicator */}
        <div
          ref={scrollCueRef}
          className="pointer-events-none absolute bottom-6 left-1/2 z-20 -translate-x-1/2 transition-opacity duration-300"
        >
          <div className="scroll-cue flex h-7 w-7 items-center justify-center rounded-full border border-[#CBEFEB]/15 bg-[#0A1622]/55 text-[#CBEFEB]/70">
            <ChevronDown className="h-3.5 w-3.5" />
          </div>
        </div>
      </div>
    </section>
  );
});
