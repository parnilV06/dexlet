"use client";

import { Coffee, Droplet } from "lucide-react";
import { useState } from "react";
import { RevealOnView } from "./RevealOnView";

interface RemindersSectionProps {
  reminderMode: "water" | "break";
  onChangeReminderMode: (mode: "water" | "break") => void;
}

const IN_OFFSETS = ["+15m", "+30m", "+1h", "+3h"] as const;
const EVERY_INTERVALS = ["15m", "30m", "1h", "2h"] as const;

export function RemindersSection({
  reminderMode,
  onChangeReminderMode,
}: RemindersSectionProps) {
  const [composerMode, setComposerMode] = useState<"in" | "at" | "every">("at");
  const [inOffset, setInOffset] = useState<string>("+15m");
  const [atTime, setAtTime] = useState<string>("1:00 PM");
  const [everyInterval, setEveryInterval] = useState<string>("1h");

  const previewText =
    composerMode === "in"
      ? `Today · ${inOffset.replace("m", " min").replace("h", " hr")} · Once`
      : composerMode === "at"
        ? atTime.trim()
          ? `Today · ${atTime.trim()} · Once`
          : "Enter a valid time (e.g. 13:00 or 1:00 PM)"
        : `Every ${everyInterval.replace("m", " min").replace("h", " hr")} · Repeats continuously`;

  return (
    <section
      id="reminders"
      data-section="reminders"
      className="snap-section flex min-h-[100dvh] items-center px-6 pb-8 pt-20 lg:h-[100dvh]"
    >
      <RevealOnView className="mx-auto grid w-full max-w-[1100px] items-center gap-8 lg:grid-cols-12 lg:gap-10">
        <div className="order-2 space-y-5 lg:order-1 lg:col-span-7">
          <div className="max-w-[520px] space-y-2">
            <p className="text-[11.5px] font-medium uppercase tracking-[0.14em] text-[#2AEAB9]/85">
              Gentle Reminders
            </p>
            <h2 className="text-[28px] font-semibold leading-[1.1] tracking-[-0.03em] text-[#E9F5F2] sm:text-[36px]">
              Nudges you&rsquo;ll actually notice.
            </h2>
            <p className="text-[14.5px] leading-[1.55] text-[#8AA0AE]">
              Editable hourly water and break reminders arrive with custom animations and a quiet
              toast pill right above Dexlet&mdash;without ever stealing keyboard focus.
            </p>
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => onChangeReminderMode("water")}
              className={`btn-ghost flex items-center gap-2 px-4 py-2 text-[12.5px] font-medium text-[#CBEFEB] ${
                reminderMode === "water"
                  ? "border-[#2AEAB9]/50 bg-[#2AEAB9]/[0.09]"
                  : "border-[#2AEAB9]/25 hover:border-[#2AEAB9]/50"
              }`}
            >
              <Droplet className="h-3.5 w-3.5 fill-[#2AEAB9] text-[#2AEAB9]" />
              Preview Water
            </button>
            <button
              type="button"
              onClick={() => onChangeReminderMode("break")}
              className={`btn-ghost flex items-center gap-2 px-4 py-2 text-[12.5px] font-medium text-[#CBEFEB] ${
                reminderMode === "break"
                  ? "border-[#CBEFEB]/45 bg-white/[0.08]"
                  : "border-[#CBEFEB]/20 hover:border-[#CBEFEB]/45"
              }`}
            >
              <Coffee className="h-3.5 w-3.5 text-[#CBEFEB]" />
              Preview Break
            </button>
          </div>

          <div className="glass-card w-full max-w-[420px] space-y-3.5 p-5">
            <div className="flex items-center justify-between gap-2">
              <span className="text-[12px] font-medium text-[#CBEFEB]">3-Mode Composer</span>
              <div className="seg-track">
                {(
                  [
                    { key: "in", label: "In" },
                    { key: "at", label: "At time" },
                    { key: "every", label: "Every" },
                  ] as const
                ).map((c) => (
                  <button
                    key={c.key}
                    type="button"
                    onClick={() => setComposerMode(c.key)}
                    className={`seg-btn px-2.5 py-1 text-[11px] ${
                      composerMode === c.key ? "active" : ""
                    }`}
                  >
                    {c.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="space-y-2.5">
              {composerMode === "in" && (
                <div className="flex flex-wrap gap-1.5">
                  {IN_OFFSETS.map((off) => (
                    <button
                      key={off}
                      type="button"
                      onClick={() => setInOffset(off)}
                      className={`seg-btn px-2.5 py-1 text-[11px] ${
                        inOffset === off ? "active bg-[#173247]/90 text-[#CBEFEB]" : "bg-white/[0.04]"
                      }`}
                    >
                      {off}
                    </button>
                  ))}
                </div>
              )}

              {composerMode === "at" && (
                <div className="flex items-center gap-2">
                  <input
                    type="text"
                    aria-label="Trigger time"
                    value={atTime}
                    onChange={(e) => setAtTime(e.target.value)}
                    className="font-mono-code flex-1 rounded-xl border border-white/10 bg-[#040d15]/80 px-3 py-1.5 text-[13px] text-[#E9F5F2] focus:border-[#2AEAB9]/50 focus:outline-none"
                  />
                  <span className="rounded-full bg-[#2AEAB9]/12 px-2.5 py-1 text-[11px] text-[#2AEAB9]">
                    Once
                  </span>
                </div>
              )}

              {composerMode === "every" && (
                <div className="flex flex-wrap gap-1.5">
                  {EVERY_INTERVALS.map((iv) => (
                    <button
                      key={iv}
                      type="button"
                      onClick={() => setEveryInterval(iv)}
                      className={`seg-btn px-2.5 py-1 text-[11px] ${
                        everyInterval === iv
                          ? "active bg-[#173247]/90 text-[#CBEFEB]"
                          : "bg-white/[0.04]"
                      }`}
                    >
                      {iv}
                    </button>
                  ))}
                </div>
              )}
            </div>

            <div className="flex items-center gap-2 text-[12px] text-[#8EA3B0]">
              <span className="h-1.5 w-1.5 rounded-full bg-[#2AEAB9]" />
              <span className="tabular">{previewText}</span>
            </div>
          </div>
        </div>

        <div className="order-1 flex flex-col items-center justify-center lg:order-2 lg:col-span-5">
          <div id="anchor-reminders" className="mascot-slot flex w-full max-w-[260px] items-center justify-center" />
          <p className="mt-2 text-[12px] text-[#8AA0AE]/75">
            {reminderMode === "water"
              ? "Floating droplet & toast pill"
              : "Steamy mug & blissful u u eyes"}
          </p>
        </div>
      </RevealOnView>
    </section>
  );
}
