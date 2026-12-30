"use client";

import { useEffect, useImperativeHandle, useRef, forwardRef } from "react";
import {
  EXPR_CYCLE,
  EXPR_LABELS,
  renderMascotFrame,
  spawnSparkles,
  type MascotExpression,
  type Particle,
} from "@/lib/mascot3d";
import { Spring } from "@/lib/spring";
import { useMotion } from "./MotionContext";

export interface MascotHandle {
  celebrate: () => void;
  hop: (velocity?: number) => void;
  startGlide: () => boolean;
  showBadge: (text: string) => void;
  setGazeBoost: (val: number) => void;
}

export interface MascotTelemetry {
  x: number;
  y: number;
  size: number;
}

interface MascotCanvasProps {
  reminderMode: "water" | "break";
  simulatedHidden: boolean;
  onActiveSectionChange: (section: string) => void;
  onHeroProgressChange: (progress: number) => void;
  onPositionTick: (info: MascotTelemetry, isGliding: boolean) => void;
  onGlideStart?: () => void;
}

const SECTION_IDS = [
  "hero",
  "features",
  "focus",
  "tasks",
  "reminders",
  "specs",
  "docs",
  "download",
];

export const MascotCanvas = forwardRef<MascotHandle, MascotCanvasProps>(function MascotCanvas(
  {
    reminderMode,
    simulatedHidden,
    onActiveSectionChange,
    onHeroProgressChange,
    onPositionTick,
    onGlideStart,
  },
  ref,
) {
  const { calmMode } = useMotion();
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const badgeRef = useRef<HTMLDivElement | null>(null);
  const badgeTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Keep latest reactive props in refs for the 60fps rAF loop
  const calmRef = useRef(calmMode);
  const reminderModeRef = useRef(reminderMode);
  const simulatedHiddenRef = useRef(simulatedHidden);
  const callbacksRef = useRef({
    onActiveSectionChange,
    onHeroProgressChange,
    onPositionTick,
    onGlideStart,
  });

  useEffect(() => {
    calmRef.current = calmMode;
  }, [calmMode]);
  useEffect(() => {
    reminderModeRef.current = reminderMode;
  }, [reminderMode]);
  useEffect(() => {
    simulatedHiddenRef.current = simulatedHidden;
  }, [simulatedHidden]);
  useEffect(() => {
    callbacksRef.current = {
      onActiveSectionChange,
      onHeroProgressChange,
      onPositionTick,
      onGlideStart,
    };
  }, [onActiveSectionChange, onHeroProgressChange, onPositionTick, onGlideStart]);

  const engineRef = useRef<{
    hopSpring: Spring;
    squashSpring: Spring;
    rotZ: Spring;
    gazeBoost: Spring;
    posX: Spring;
    posY: Spring;
    particles: Particle[];
    activeExpr: MascotExpression;
    exprTimer: number;
    glideState: { t: number; duration: number; originX: number; originY: number } | null;
    showBadge: (text: string) => void;
  } | null>(null);

  useImperativeHandle(ref, () => ({
    celebrate() {
      const eng = engineRef.current;
      if (!eng) return;
      eng.activeExpr = "celebrate";
      eng.exprTimer = 1.6;
      eng.hopSpring.vel += 260;
      eng.squashSpring.vel += 2.2;
      eng.rotZ.vel += 1.4;
      spawnSparkles(eng.particles, eng.posX.value, eng.posY.value - 20, 14);
    },
    hop(velocity = 120) {
      const eng = engineRef.current;
      if (!eng) return;
      eng.hopSpring.vel += velocity;
    },
    startGlide() {
      const eng = engineRef.current;
      if (!eng || eng.glideState) return false;
      eng.glideState = {
        t: 0,
        duration: 5.4,
        originX: eng.posX.value,
        originY: eng.posY.value,
      };
      eng.activeExpr = "excited";
      eng.exprTimer = 1.0;
      callbacksRef.current.onGlideStart?.();
      return true;
    },
    showBadge(text: string) {
      engineRef.current?.showBadge(text);
    },
    setGazeBoost(val: number) {
      engineRef.current?.gazeBoost.set(val);
    },
  }));

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    let vw = window.innerWidth;
    let vh = window.innerHeight;
    let dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      vw = window.innerWidth;
      vh = window.innerHeight;
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(vw * dpr);
      canvas.height = Math.floor(vh * dpr);
      canvas.style.width = `${vw}px`;
      canvas.style.height = `${vh}px`;
    };
    resize();
    window.addEventListener("resize", resize);

    const posX = new Spring(vw * 0.5, 130, 20);
    const posY = new Spring(-160, 120, 18);
    const sizeS = new Spring(vw >= 1024 ? 330 : 210, 130, 20);
    const rotX = new Spring(0.14, 150, 18);
    const rotY = new Spring(-0.18, 150, 18);
    const rotZ = new Spring(0, 180, 20);
    const hopSpring = new Spring(0, 260, 16);
    const squashSpring = new Spring(0, 240, 15);
    const gazeX = new Spring(0, 180, 20);
    const gazeY = new Spring(0, 180, 20);
    const gazeBoost = new Spring(0, 140, 18);
    const heroBeatProgress = new Spring(0, 160, 24);
    const mascotOpacity = new Spring(1, 160, 22);
    const propHeadphones = new Spring(0, 140, 22);
    const propWater = new Spring(0, 140, 22);
    const propBreak = new Spring(0, 140, 22);

    const showBadge = (text: string) => {
      const el = badgeRef.current;
      if (!el) return;
      el.textContent = text;
      el.classList.add("visible");
      if (badgeTimerRef.current) clearTimeout(badgeTimerRef.current);
      badgeTimerRef.current = setTimeout(() => el.classList.remove("visible"), 1800);
    };

    const particles: Particle[] = [];
    const eng = {
      hopSpring,
      squashSpring,
      rotZ,
      gazeBoost,
      posX,
      posY,
      particles,
      activeExpr: "neutral" as MascotExpression,
      exprTimer: 0,
      glideState: null as { t: number; duration: number; originX: number; originY: number } | null,
      showBadge,
    };
    engineRef.current = eng;

    let mouseX = vw * 0.5;
    let mouseY = vh * 0.5;
    let isHovering = false;
    let exprIdx = 0;
    let blinkTimer = 3.2;
    let blinkState = 0;
    let landingRipple = 0;
    let landingTriggered = false;
    let lastReportedSection = "hero";

    const onMouseMove = (e: MouseEvent) => {
      mouseX = e.clientX;
      mouseY = e.clientY;
      const dx = mouseX - posX.value;
      const dy = mouseY - posY.value;
      const hitR = sizeS.value * 0.48;
      isHovering = dx * dx + dy * dy <= hitR * hitR;
      document.body.style.cursor = isHovering ? "pointer" : "";
    };

    const onClick = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (target?.closest("button, a, input, textarea, nav, aside, [role='dialog']")) return;
      const dx = e.clientX - posX.value;
      const dy = e.clientY - posY.value;
      const hitR = sizeS.value * 0.5;
      if (dx * dx + dy * dy <= hitR * hitR) {
        const next = EXPR_CYCLE[exprIdx % EXPR_CYCLE.length];
        exprIdx++;
        eng.activeExpr = next;
        eng.exprTimer = 1.65;
        hopSpring.vel += 240;
        squashSpring.vel += 2.0;
        rotZ.vel += (Math.random() > 0.5 ? 1 : -1) * 1.8;
        spawnSparkles(particles, posX.value, posY.value, 12);
        if (next !== "neutral") {
          showBadge(EXPR_LABELS[next]);
        }
      }
    };

    window.addEventListener("mousemove", onMouseMove);
    window.addEventListener("click", onClick);

    const getTargetAnchor = () => {
      const heroEl = document.getElementById("hero");
      let rawHeroP = 0;
      if (heroEl) {
        const r = heroEl.getBoundingClientRect();
        const scrollable = Math.max(1, r.height - vh);
        rawHeroP = Math.max(0, Math.min(1, -r.top / scrollable));
      }
      heroBeatProgress.set(rawHeroP);

      const mid = vh * 0.45;
      let current = "hero";
      for (const id of SECTION_IDS) {
        const el = document.getElementById(id);
        if (!el) continue;
        const r = el.getBoundingClientRect();
        if (id === "hero") {
          if (r.bottom > mid) current = "hero";
        } else if (r.top <= mid) {
          current = id;
        }
      }

      if (current !== lastReportedSection) {
        lastReportedSection = current;
        callbacksRef.current.onActiveSectionChange(current);
      }

      const isDesktop = vw >= 1024;
      if (current === "hero") {
        const bp = Math.max(0, Math.min(1, (rawHeroP - 0.28) / 0.34));
        return {
          current,
          x: vw * 0.5,
          y: vh * (isDesktop ? 0.56 + bp * 0.08 : 0.58 + bp * 0.06),
          size: isDesktop ? 330 - bp * 32 : 210 - bp * 18,
        };
      }
      const slotMap: Record<string, { id: string; ds: number; ms: number }> = {
        features: { id: "anchor-features", ds: 150, ms: 120 },
        focus: { id: "anchor-focus", ds: 152, ms: 120 },
        tasks: { id: "anchor-tasks", ds: 148, ms: 118 },
        reminders: { id: "anchor-reminders", ds: 150, ms: 118 },
        download: { id: "anchor-download", ds: 196, ms: 155 },
      };
      const slot = slotMap[current];
      if (slot) {
        const el = document.getElementById(slot.id);
        if (el) {
          const r = el.getBoundingClientRect();
          return {
            current,
            x: r.left + r.width / 2,
            y: r.top + r.height / 2,
            size: isDesktop ? slot.ds : slot.ms,
          };
        }
      }
      return {
        current,
        x: vw - (isDesktop ? 105 : 64),
        y: vh - (isDesktop ? 88 : 68),
        size: isDesktop ? 82 : 64,
      };
    };

    let rafId = 0;
    let lastTime = performance.now();
    let elapsed = 0;

    const frame = (now: number) => {
      const dt = Math.min((now - lastTime) / 1000, 0.05);
      lastTime = now;
      elapsed += dt;

      const calm = calmRef.current;
      const target = getTargetAnchor();

      if (!landingTriggered && elapsed > 0.55) {
        landingTriggered = true;
        landingRipple = 0.01;
        squashSpring.vel += 1.4;
      }
      if (landingRipple > 0 && landingRipple < 1) {
        landingRipple += dt * 0.95;
        if (landingRipple >= 1) landingRipple = 0;
      }

      if (eng.glideState) {
        eng.glideState.t += dt;
        const p = eng.glideState.t / eng.glideState.duration;
        const leftBound = 92;
        const rightBound = vw - 92;
        const bottomY = vh - 76;
        if (p < 0.12) {
          const k = p / 0.12;
          posX.set(eng.glideState.originX);
          posY.set(eng.glideState.originY + (bottomY - eng.glideState.originY) * k);
          sizeS.set(92);
        } else if (p < 0.45) {
          const k = (p - 0.12) / 0.33;
          const ease = k < 0.5 ? 2 * k * k : 1 - Math.pow(-2 * k + 2, 2) / 2;
          posX.set(rightBound + (leftBound - rightBound) * ease);
          posY.set(bottomY - Math.sin(k * Math.PI * 3) * 14);
          rotZ.set(-0.12);
          if (!calm && Math.random() < 0.35) {
            particles.push({
              x: posX.value + 16,
              y: posY.value + 6,
              vx: 25 + Math.random() * 20,
              vy: (Math.random() - 0.5) * 12,
              life: 0,
              maxLife: 0.45,
              size: 3 + Math.random() * 2.5,
              color: "#2AEAB9",
              kind: "dot",
            });
          }
        } else if (p < 0.62) {
          posX.set(leftBound);
          posY.set(bottomY - Math.sin(elapsed * 4) * 5);
          rotZ.set(0.06);
        } else if (p < 0.92) {
          const k = (p - 0.62) / 0.3;
          const ease = k < 0.5 ? 2 * k * k : 1 - Math.pow(-2 * k + 2, 2) / 2;
          posX.set(leftBound + (eng.glideState.originX - leftBound) * ease);
          posY.set(bottomY - Math.sin(k * Math.PI * 3) * 12);
          rotZ.set(0.12);
        } else {
          eng.glideState = null;
          hopSpring.vel += 140;
        }
      } else {
        posX.set(target.x);
        posY.set(target.y);
        sizeS.set(target.size);
        rotZ.set(isHovering ? Math.sin(elapsed * 3) * 0.04 : 0);
      }

      const dx = mouseX - posX.value;
      const dy = mouseY - posY.value;
      const normX = Math.max(-1, Math.min(1, dx / (vw * 0.38)));
      const normY = Math.max(-1, Math.min(1, dy / (vh * 0.38)));
      rotY.set(normX * (isHovering ? 0.38 : 0.24));
      rotX.set(-normY * (isHovering ? 0.24 : 0.14) + 0.05);
      gazeX.set(normX * 1.0 + gazeBoost.value);
      gazeY.set(normY * 0.65);

      propHeadphones.set(target.current === "focus" ? 1 : 0);
      propWater.set(target.current === "reminders" && reminderModeRef.current === "water" ? 1 : 0);
      propBreak.set(target.current === "reminders" && reminderModeRef.current === "break" ? 1 : 0);

      if (eng.exprTimer > 0) {
        eng.exprTimer -= dt;
        if (eng.exprTimer <= 0) eng.activeExpr = "neutral";
      }
      blinkTimer -= dt;
      if (blinkTimer <= 0) {
        blinkState = 0.12;
        blinkTimer = 3.0 + Math.random() * 2.2;
      }
      if (blinkState > 0) blinkState -= dt;

      posX.step(dt, calm);
      posY.step(dt, calm);
      sizeS.step(dt, calm);
      rotX.step(dt, calm);
      rotY.step(dt, calm);
      rotZ.step(dt, calm);
      hopSpring.step(dt, calm);
      squashSpring.step(dt, calm);
      gazeX.step(dt, calm);
      gazeY.step(dt, calm);
      gazeBoost.step(dt, calm);
      propHeadphones.step(dt, calm);
      propWater.step(dt, calm);
      propBreak.step(dt, calm);
      heroBeatProgress.step(dt, calm);
      mascotOpacity.set(simulatedHiddenRef.current && target.current === "specs" ? 0.16 : 1);
      mascotOpacity.step(dt, calm);

      callbacksRef.current.onHeroProgressChange(heroBeatProgress.value);
      callbacksRef.current.onPositionTick(
        { x: posX.value, y: posY.value, size: sizeS.value },
        Boolean(eng.glideState),
      );

      if (badgeRef.current) {
        badgeRef.current.style.left = `${posX.value}px`;
        badgeRef.current.style.top = `${posY.value + sizeS.value * 0.54}px`;
      }

      const hoverBob = calm ? 0 : Math.sin(elapsed * 2.0) * (sizeS.value * 0.025);
      renderMascotFrame(
        ctx,
        {
          vw,
          vh,
          dpr,
          cx: posX.value,
          cy: posY.value + hoverBob - hopSpring.value * 0.28,
          baseY: posY.value,
          size: sizeS.value,
          rotX: rotX.value,
          rotY: rotY.value,
          rotZ: rotZ.value,
          squash: squashSpring.value,
          gazeX: gazeX.value,
          gazeY: gazeY.value,
          opacity: mascotOpacity.value,
          elapsed,
          calmMode: calm,
          isHovering,
          blinkOpen: blinkState <= 0,
          expression: eng.activeExpr,
          activeSection: target.current,
          landingRipple,
          propHeadphones: propHeadphones.value,
          propWater: propWater.value,
          propBreak: propBreak.value,
          particles,
        },
        dt,
      );

      rafId = requestAnimationFrame(frame);
    };

    rafId = requestAnimationFrame(frame);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener("resize", resize);
      window.removeEventListener("mousemove", onMouseMove);
      window.removeEventListener("click", onClick);
      document.body.style.cursor = "";
      if (badgeTimerRef.current) clearTimeout(badgeTimerRef.current);
    };
  }, []);

  return (
    <>
      <canvas
        ref={canvasRef}
        aria-hidden="true"
        className="pointer-events-none fixed inset-0 z-20 h-screen w-screen"
      />
      <div
        ref={badgeRef}
        className="mascot-status-badge glass-pill whitespace-nowrap px-3 py-1 text-[11.5px] font-medium tracking-wide text-[#CBEFEB]"
      >
        Happy ^ ^
      </div>
    </>
  );
});
