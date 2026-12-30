"use client";

import { Coffee, Droplet } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { DownloadModal } from "@/components/DownloadModal";
import { MascotCanvas, type MascotHandle, type MascotTelemetry } from "@/components/MascotCanvas";
import { Navbar } from "@/components/Navbar";
import { ProgressDots } from "@/components/ProgressDots";
import { useToast } from "@/components/Toast";
import { DocsGatewaySection } from "./DocsGatewaySection";
import { DownloadCtaSection } from "./DownloadCtaSection";
import { FOCUS_TOTAL_SECS, FocusSection, formatMMSS } from "./FocusSection";
import { HeroSection } from "./HeroSection";
import { OpenSourceSection } from "./OpenSourceSection";
import { RemindersSection } from "./RemindersSection";
import { SpecsSection } from "./SpecsSection";
import { StatsSection } from "./StatsSection";
import { TasksNotesSection } from "./TasksNotesSection";

export function LandingPage() {
  const { showToast } = useToast();
  const mascotRef = useRef<MascotHandle | null>(null);
  const beat1Ref = useRef<HTMLDivElement | null>(null);
  const beat2Ref = useRef<HTMLDivElement | null>(null);
  const beat2ActionsRef = useRef<HTMLDivElement | null>(null);
  const scrollCueRef = useRef<HTMLDivElement | null>(null);
  const miniPillRef = useRef<HTMLDivElement | null>(null);
  const toastPillRef = useRef<HTMLDivElement | null>(null);
  const sectionRef = useRef("hero");

  const [activeSection, setActiveSection] = useState("hero");
  const [downloadOpen, setDownloadOpen] = useState(false);
  const [reminderMode, setReminderMode] = useState<"water" | "break">("water");
  const [simulatedHidden, setSimulatedHidden] = useState(false);

  // Focus timer state (shared between Focus section and floating mini-pill)
  const [focusRemaining, setFocusRemaining] = useState(24 * 60 + 18);
  const [focusRunning, setFocusRunning] = useState(false);

  useEffect(() => {
    document.documentElement.classList.add("landing-snap");
    return () => document.documentElement.classList.remove("landing-snap");
  }, []);

  useEffect(() => {
    if (!focusRunning) return;
    const id = setInterval(() => {
      setFocusRemaining((prev) => (prev > 0 ? prev - 1 : 0));
    }, 1000);
    return () => clearInterval(id);
  }, [focusRunning]);

  // Trigger completion side effects cleanly outside state updater (zero React warnings)
  useEffect(() => {
    if (focusRunning && focusRemaining === 0) {
      setFocusRunning(false);
      mascotRef.current?.celebrate();
      showToast("Focus session complete!");
    }
  }, [focusRemaining, focusRunning, showToast]);

  const handleActiveSectionChange = useCallback((section: string) => {
    sectionRef.current = section;
    setActiveSection(section);
  }, []);

  const handleHeroProgressChange = useCallback((bp: number) => {
    const beat1Out = Math.max(0, Math.min(1, (bp - 0.16) / 0.24));
    const beat2In = Math.max(0, Math.min(1, (bp - 0.30) / 0.26));

    if (beat1Ref.current) {
      beat1Ref.current.style.opacity = (1 - beat1Out).toFixed(3);
      beat1Ref.current.style.transform = `translate3d(0, ${(-beat1Out * 36).toFixed(1)}px, 0) scale(${(1 - beat1Out * 0.05).toFixed(3)})`;
    }
    if (beat2Ref.current) {
      beat2Ref.current.style.opacity = beat2In.toFixed(3);
      beat2Ref.current.style.transform = `translate3d(0, ${((1 - beat2In) * 24).toFixed(1)}px, 0)`;
    }
    if (beat2ActionsRef.current) {
      // Strictly enable pointer events ONLY on the actual button row once solidly visible
      beat2ActionsRef.current.style.pointerEvents = beat2In > 0.65 ? "auto" : "none";
    }
    if (scrollCueRef.current) {
      scrollCueRef.current.style.opacity = bp > 0.14 ? "0" : "1";
    }
  }, []);

  const handlePositionTick = useCallback((info: MascotTelemetry, isGliding: boolean) => {
    const current = sectionRef.current;
    if (miniPillRef.current) {
      miniPillRef.current.style.left = `${info.x}px`;
      miniPillRef.current.style.top = `${info.y - info.size * 0.68}px`;
      miniPillRef.current.classList.toggle("visible", current === "focus" && !isGliding);
    }
    if (toastPillRef.current) {
      toastPillRef.current.style.left = `${info.x}px`;
      toastPillRef.current.style.top = `${info.y - info.size * 0.65}px`;
      toastPillRef.current.classList.toggle("visible", current === "reminders" && !isGliding);
    }
  }, []);

  const focusProgress = 1 - focusRemaining / FOCUS_TOTAL_SECS;
  const miniPillDashOffset = (47.12 * (1 - focusProgress)).toFixed(2);

  const handleChangeReminderMode = (mode: "water" | "break") => {
    setReminderMode(mode);
    mascotRef.current?.showBadge(mode === "water" ? "Water reminder" : "Break reminder");
    mascotRef.current?.hop(110);
  };

  const handleToggleHotkeyDemo = () => {
    setSimulatedHidden((prev) => {
      const next = !prev;
      mascotRef.current?.showBadge(next ? "Tucked away (Ctrl+Alt+D)" : "Summoned!");
      if (!next) mascotRef.current?.hop(180);
      return next;
    });
  };

  return (
    <>
      <div className="ambient-bg" aria-hidden="true" />
      <div className="grain-overlay" aria-hidden="true" />

      <MascotCanvas
        ref={mascotRef}
        reminderMode={reminderMode}
        simulatedHidden={simulatedHidden}
        onActiveSectionChange={handleActiveSectionChange}
        onHeroProgressChange={handleHeroProgressChange}
        onPositionTick={handlePositionTick}
        onGlideStart={() => showToast("Dexlet is taking a Desktop Glide lap")}
      />

      {/* Floating Mini-Pill beside Dexlet during Focus Section */}
      <div
        ref={miniPillRef}
        onClick={() => document.getElementById("focus")?.scrollIntoView({ behavior: "smooth" })}
        role="button"
        tabIndex={0}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            document.getElementById("focus")?.scrollIntoView({ behavior: "smooth" });
          }
        }}
        title="Jump to Focus timer"
        className="mascot-attachment glass-pill flex cursor-pointer items-center gap-2 px-3 py-1.5 text-xs font-medium text-[#E9F5F2]"
      >
        <svg width="16" height="16" viewBox="0 0 20 20" className="-rotate-90" aria-hidden="true">
          <circle
            cx="10"
            cy="10"
            r="7.5"
            stroke="rgba(203,239,235,0.16)"
            strokeWidth="2.2"
            fill="none"
          />
          <circle
            cx="10"
            cy="10"
            r="7.5"
            stroke="#2AEAB9"
            strokeWidth="2.2"
            fill="none"
            strokeLinecap="round"
            strokeDasharray="47.12"
            strokeDashoffset={miniPillDashOffset}
          />
        </svg>
        <span className="tabular tracking-tight">{formatMMSS(focusRemaining)}</span>
      </div>

      {/* Floating Reminder Toast Pill above Dexlet during Reminders Section */}
      <div
        ref={toastPillRef}
        className="mascot-attachment glass-card flex min-w-[238px] items-center gap-3 px-3.5 py-2.5"
        style={{ borderRadius: 16 }}
      >
        <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-[#2AEAB9]/15 text-[#2AEAB9]">
          {reminderMode === "water" ? (
            <Droplet className="h-3.5 w-3.5 fill-current" />
          ) : (
            <Coffee className="h-3.5 w-3.5" />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="truncate text-[13px] font-semibold leading-tight text-[#E9F5F2]">
            {reminderMode === "water" ? "Drink water" : "Take a break"}
          </div>
          <div className="mt-0.5 text-[11px] leading-tight text-[#8AA0AE]">Every 1 hr</div>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => {
              mascotRef.current?.celebrate();
              showToast("Reminder marked Done");
            }}
            className="cursor-pointer rounded-full bg-[#2AEAB9] px-2 py-1 text-[11px] font-semibold text-[#04111B] transition hover:brightness-105"
          >
            Done
          </button>
          <button
            type="button"
            onClick={() => {
              mascotRef.current?.hop(90);
              showToast("Snoozed for 5 minutes");
            }}
            className="cursor-pointer rounded-full bg-[#173247]/80 px-2 py-1 text-[11px] font-medium text-[#CBEFEB] transition hover:bg-[#173247]"
          >
            +5m
          </button>
        </div>
      </div>

      <Navbar activeSection={activeSection} onOpenDownload={() => setDownloadOpen(true)} />
      <ProgressDots activeSection={activeSection} />

      <main className="relative z-10">
        <HeroSection
          beat1Ref={beat1Ref}
          beat2Ref={beat2Ref}
          beat2ActionsRef={beat2ActionsRef}
          scrollCueRef={scrollCueRef}
          onOpenDownload={() => setDownloadOpen(true)}
        />
        <StatsSection
          onAppHover={(hovering) => mascotRef.current?.setGazeBoost(hovering ? 0.35 : 0)}
        />
        <FocusSection
          remaining={focusRemaining}
          running={focusRunning}
          onToggleRun={() => {
            if (!focusRunning) mascotRef.current?.hop(140);
            setFocusRunning((prev) => !prev);
          }}
          onSkip={() => {
            setFocusRunning(false);
            setFocusRemaining(FOCUS_TOTAL_SECS);
            mascotRef.current?.celebrate();
            showToast("Skipped to next block");
          }}
          onReset={() => {
            setFocusRunning(false);
            setFocusRemaining(FOCUS_TOTAL_SECS);
          }}
        />
        <TasksNotesSection onTaskCompleted={() => mascotRef.current?.celebrate()} />
        <RemindersSection
          reminderMode={reminderMode}
          onChangeReminderMode={handleChangeReminderMode}
        />
        <SpecsSection
          simulatedHidden={simulatedHidden}
          onToggleHotkeyDemo={handleToggleHotkeyDemo}
          onPreviewGlide={() => mascotRef.current?.startGlide()}
        />
        <DocsGatewaySection />
        <OpenSourceSection />
        <DownloadCtaSection onOpenDownload={() => setDownloadOpen(true)} />
      </main>

      <DownloadModal open={downloadOpen} onClose={() => setDownloadOpen(false)} />
    </>
  );
}
