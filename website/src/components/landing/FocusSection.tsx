"use client";

import { RevealOnView } from "./RevealOnView";

export const FOCUS_TOTAL_SECS = 25 * 60;

export function formatMMSS(sec: number): string {
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

interface FocusSectionProps {
  remaining: number;
  running: boolean;
  onToggleRun: () => void;
  onSkip: () => void;
  onReset: () => void;
}

export function FocusSection({
  remaining,
  running,
  onToggleRun,
  onSkip,
  onReset,
}: FocusSectionProps) {
  const isIdle = !running && remaining === FOCUS_TOTAL_SECS;
  const progress = 1 - remaining / FOCUS_TOTAL_SECS;
  const dashOffset = 414.69 * (1 - progress);

  return (
    <section
      id="focus"
      data-section="focus"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto grid w-full max-w-[1100px] items-center gap-8 lg:grid-cols-12 lg:gap-10">
        <div className="order-2 space-y-5 lg:order-1 lg:col-span-7">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Focus Timer &middot; Overlay-Owned
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Deep focus without another app.
            </h2>
            <p className="text-[14.5px] leading-[1.55] text-[#8AA0AE]">
              The timer lives inside the resident overlay&mdash;closing the popover keeps your
              session ticking on a quiet floating mini-pill beside Dexlet while it wears its
              over-ear headphones.
            </p>
          </div>

          <div className="glass-card w-full max-w-[392px] space-y-4 p-5">
            <div className="flex items-center justify-between">
              <span className="rounded-full border border-[#2AEAB9]/20 bg-[#2AEAB9]/12 px-2.5 py-1 text-[11px] font-semibold text-[#2AEAB9]">
                Focus Session
              </span>
              <div className="flex items-center gap-1.5" aria-label="Focus block progress: 2 of 4">
                <span className="h-2 w-2 rounded-full bg-[#2AEAB9]" />
                <span className="h-2 w-2 rounded-full bg-[#2AEAB9]" />
                <span className="h-2 w-2 rounded-full bg-white/15" />
                <span className="h-2 w-2 rounded-full bg-white/15" />
              </div>
            </div>

            <div className="flex justify-center py-1">
              <div className="relative flex h-[152px] w-[152px] items-center justify-center">
                <svg width="152" height="152" viewBox="0 0 152 152" className="-rotate-90">
                  <circle
                    cx="76"
                    cy="76"
                    r="66"
                    stroke="rgba(203,239,235,0.09)"
                    strokeWidth="6"
                    fill="none"
                  />
                  <circle
                    cx="76"
                    cy="76"
                    r="66"
                    stroke="#2AEAB9"
                    strokeWidth="6"
                    fill="none"
                    strokeLinecap="round"
                    strokeDasharray="414.69"
                    strokeDashoffset={dashOffset}
                    style={{ transition: "stroke-dashoffset 0.35s linear" }}
                  />
                </svg>
                <div className="absolute text-center">
                  <div className="tabular text-[36px] font-semibold leading-none tracking-[-0.03em] text-[#E9F5F2]">
                    {formatMMSS(remaining)}
                  </div>
                  <div className="mt-1.5 text-[11.5px] text-[#8AA0AE]">
                    {running ? "Focusing..." : isIdle ? "Idle" : "Paused"}
                  </div>
                </div>
              </div>
            </div>

            <div className="flex items-center justify-center gap-2">
              <button
                type="button"
                onClick={onToggleRun}
                className="btn-primary min-w-[132px] px-5 py-2 text-[13px]"
              >
                {running ? "Pause" : isIdle ? "Start Focus" : "Resume"}
              </button>
              <button
                type="button"
                onClick={onSkip}
                disabled={isIdle}
                className="btn-ghost px-3.5 py-2 text-[12.5px] font-medium disabled:pointer-events-none disabled:opacity-35"
              >
                Skip
              </button>
              <button
                type="button"
                onClick={onReset}
                disabled={isIdle}
                className="btn-ghost px-3.5 py-2 text-[12.5px] font-medium disabled:pointer-events-none disabled:opacity-35"
              >
                Reset
              </button>
            </div>
          </div>
        </div>

        <div className="order-1 flex flex-col items-center justify-center lg:order-2 lg:col-span-5">
          <div id="anchor-focus" className="mascot-slot flex w-full max-w-[260px] items-center justify-center" />
          <p className="mt-2 text-[12px] text-[#8AA0AE]/75">Over-ear headphones &amp; live mini-pill</p>
        </div>
      </RevealOnView>
    </section>
  );
}
