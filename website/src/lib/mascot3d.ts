/**
 * Zero-dependency HTML5 Canvas procedural 3D rounded-hexagon Dexlet mascot engine.
 * Proportions, connected star-tipped antennae, visor chamfer, dual eye highlights,
 * and smile match `design/desklet-main.png` and `design/desklet-main-vector.svg`.
 */

export interface HexCorner {
  p1: { x: number; y: number };
  curr: { x: number; y: number };
  p2: { x: number; y: number };
}

export interface ProjectedPoint {
  x: number;
  y: number;
  z: number;
  s: number;
}

export interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  size: number;
  color: string;
  kind: "spark" | "dot";
}

export type MascotExpression = "neutral" | "celebrate" | "pet" | "wink" | "excited";

export const EXPR_CYCLE: MascotExpression[] = ["celebrate", "pet", "wink", "excited"];

export const EXPR_LABELS: Record<Exclude<MascotExpression, "neutral">, string> = {
  celebrate: "Happy ^ ^",
  pet: "Blissful u u",
  wink: "Wink ;)",
  excited: "Perked up!",
};

export interface MascotRenderState {
  vw: number;
  vh: number;
  dpr: number;
  cx: number;
  cy: number;
  baseY: number;
  size: number;
  rotX: number;
  rotY: number;
  rotZ: number;
  squash: number;
  gazeX: number;
  gazeY: number;
  opacity: number;
  elapsed: number;
  isHovering: boolean;
  blinkOpen: boolean;
  expression: MascotExpression;
  activeSection: string;
  landingRipple: number;
  propHeadphones: number;
  propWater: number;
  propBreak: number;
  particles: Particle[];
}

export function buildRoundedHex(
  rx: number,
  ry: number,
  flatRatio = 0.44,
  cornerRatio = 0.16,
): HexCorner[] {
  const raw = [
    { x: -flatRatio * rx, y: -ry },
    { x: flatRatio * rx, y: -ry },
    { x: rx, y: 0 },
    { x: flatRatio * rx, y: ry },
    { x: -flatRatio * rx, y: ry },
    { x: -rx, y: 0 },
  ];
  const pts: HexCorner[] = [];
  for (let i = 0; i < 6; i++) {
    const prev = raw[(i + 5) % 6];
    const curr = raw[i];
    const next = raw[(i + 1) % 6];
    const v1x = prev.x - curr.x;
    const v1y = prev.y - curr.y;
    const v2x = next.x - curr.x;
    const v2y = next.y - curr.y;
    pts.push({
      p1: { x: curr.x + v1x * cornerRatio, y: curr.y + v1y * cornerRatio },
      curr,
      p2: { x: curr.x + v2x * cornerRatio, y: curr.y + v2y * cornerRatio },
    });
  }
  return pts;
}

export function project3D(
  x: number,
  y: number,
  z: number,
  rx: number,
  ry: number,
  rz: number,
  focal = 700,
): ProjectedPoint {
  const x1 = x * Math.cos(ry) + z * Math.sin(ry);
  const z1 = -x * Math.sin(ry) + z * Math.cos(ry);
  const y1 = y;

  const y2 = y1 * Math.cos(rx) - z1 * Math.sin(rx);
  const z2 = y1 * Math.sin(rx) + z1 * Math.cos(rx);
  const x2 = x1;

  const x3 = x2 * Math.cos(rz) - y2 * Math.sin(rz);
  const y3 = x2 * Math.sin(rz) + y2 * Math.cos(rz);

  const s = focal / (focal + z2);
  return { x: x3 * s, y: y3 * s, z: z2, s };
}

function traceProjectedHex(
  ctx: CanvasRenderingContext2D,
  hexPts: HexCorner[],
  z: number,
  rx: number,
  ry: number,
  rz: number,
): void {
  ctx.beginPath();
  for (let i = 0; i < 6; i++) {
    const { p1, curr, p2 } = hexPts[i];
    const pp1 = project3D(p1.x, p1.y, z, rx, ry, rz);
    const pc = project3D(curr.x, curr.y, z, rx, ry, rz);
    const pp2 = project3D(p2.x, p2.y, z, rx, ry, rz);
    if (i === 0) ctx.moveTo(pp1.x, pp1.y);
    else ctx.lineTo(pp1.x, pp1.y);
    ctx.quadraticCurveTo(pc.x, pc.y, pp2.x, pp2.y);
  }
  ctx.closePath();
}

export function drawSparkDiamond(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  r: number,
  color: string,
  alpha = 1,
  rotation = 0,
): void {
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(x, y);
  if (rotation) ctx.rotate(rotation);
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.moveTo(0, -r);
  ctx.quadraticCurveTo(r * 0.24, -r * 0.24, r, 0);
  ctx.quadraticCurveTo(r * 0.24, r * 0.24, 0, r);
  ctx.quadraticCurveTo(-r * 0.24, r * 0.24, -r, 0);
  ctx.quadraticCurveTo(-r * 0.24, -r * 0.24, 0, -r);
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}

/**
 * Draw one blueprint-faithful connected antenna: slender stem anchored inside
 * the flat top shoulder edge, rising continuously into a tilted 4-point diamond
 * star (#2AEAB9 outer diamond with #061826 inner core).
 */
function drawConnectedAntenna(
  ctx: CanvasRenderingContext2D,
  side: -1 | 1,
  rx: number,
  ry: number,
  w: number,
  zPlane: number,
  rotX: number,
  rotY: number,
  rotZ: number,
  sway: number,
): void {
  const baseX = side * rx * 0.305;
  const baseY = -ry * 0.94; // slightly embedded inside flat top edge so never detached
  const stemLen = ry * 0.30;
  const baseTilt = side * 0.24 + sway;

  const tipX = baseX + Math.sin(baseTilt) * stemLen;
  const tipY = baseY - Math.cos(baseTilt) * stemLen;
  const midX = baseX + Math.sin(baseTilt * 0.55) * (stemLen * 0.5);
  const midY = baseY - Math.cos(baseTilt * 0.55) * (stemLen * 0.5);

  const pBase = project3D(baseX, baseY, zPlane, rotX, rotY, rotZ);
  const pMid = project3D(midX, midY, zPlane, rotX, rotY, rotZ);
  const pTip = project3D(tipX, tipY, zPlane, rotX, rotY, rotZ);

  // Subtle darker back-side stem rim drawn first (normal source-over, no composite side effects)
  const pBaseBack = project3D(baseX, baseY, zPlane + w * 0.04, rotX, rotY, rotZ);
  const pTipBack = project3D(tipX, tipY, zPlane + w * 0.04, rotX, rotY, rotZ);
  ctx.save();
  ctx.lineCap = "round";
  ctx.strokeStyle = "#128A72";
  ctx.lineWidth = Math.max(2.6, w * 0.024);
  ctx.beginPath();
  ctx.moveTo(pBaseBack.x, pBaseBack.y);
  ctx.lineTo(pTipBack.x, pTipBack.y);
  ctx.stroke();

  // Connected tapered Aurora Mint front stem
  ctx.strokeStyle = "#2AEAB9";
  ctx.lineWidth = Math.max(2.6, w * 0.024);
  ctx.beginPath();
  ctx.moveTo(pBase.x, pBase.y);
  ctx.quadraticCurveTo(pMid.x, pMid.y, pTip.x, pTip.y);
  ctx.stroke();
  ctx.restore();

  // Tilted 4-point diamond star tip (outer #2AEAB9, inner #061826 core)
  const starR = w * 0.074;
  const starRot = rotZ + baseTilt * 0.85;
  drawSparkDiamond(ctx, pTip.x, pTip.y, starR, "#2AEAB9", 1, starRot);
  drawSparkDiamond(ctx, pTip.x, pTip.y, starR * 0.48, "#061826", 1, starRot);
}

export function spawnSparkles(
  particles: Particle[],
  cx: number,
  cy: number,
  count = 12,
  color = "#2AEAB9",
): void {
  for (let i = 0; i < count; i++) {
    const angle = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.4;
    const speed = 75 + Math.random() * 115;
    particles.push({
      x: cx,
      y: cy,
      vx: Math.cos(angle) * speed,
      vy: Math.sin(angle) * speed - 20,
      life: 0,
      maxLife: 0.65 + Math.random() * 0.45,
      size: 4 + Math.random() * 5,
      color: i % 3 === 0 ? "#CBEFEB" : color,
      kind: "spark",
    });
  }
}

export function renderMascotFrame(ctx: CanvasRenderingContext2D, s: MascotRenderState, dt: number): void {
  const { vw, vh, dpr, cx, cy, baseY, size: w, rotX, rotY, rotZ, elapsed } = s;

  ctx.save();
  ctx.scale(dpr, dpr);
  ctx.clearRect(0, 0, vw, vh);
  ctx.globalAlpha = s.opacity;

  // Blueprint proportions from design/desklet-main-vector.svg
  const rx = w * 0.48;
  const ry = rx * 0.874;
  const thickness = w * 0.175;
  const frontZ = -thickness * 0.35;

  // Expanding landing ripple in Hero fog
  if (s.landingRipple > 0 && s.activeSection === "hero") {
    ctx.save();
    ctx.globalAlpha = (1 - s.landingRipple) * 0.42;
    ctx.strokeStyle = "#2AEAB9";
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.ellipse(
      cx,
      baseY + ry * 1.14,
      rx * (0.8 + s.landingRipple * 1.1),
      ry * (0.17 + s.landingRipple * 0.17),
      0,
      0,
      Math.PI * 2,
    );
    ctx.stroke();
    ctx.restore();
  }

  // Draw mascot transform
  ctx.save();
  ctx.translate(cx, cy);
  const sq = Math.max(-0.14, Math.min(0.14, s.squash * 0.08));
  ctx.scale(1 + sq, 1 - sq);

  // Soft ambient glow behind mascot
  const glow = ctx.createRadialGradient(0, 0, rx * 0.2, 0, 0, rx * 1.48);
  glow.addColorStop(0, "rgba(42, 234, 185, 0.18)");
  glow.addColorStop(1, "rgba(42, 234, 185, 0)");
  ctx.fillStyle = glow;
  ctx.beginPath();
  ctx.arc(0, 0, rx * 1.48, 0, Math.PI * 2);
  ctx.fill();

  const outerHex = buildRoundedHex(rx, ry, 0.44, 0.16);
  const innerHex = buildRoundedHex(rx * 0.72, ry * 0.495, 0.58, 0.18);

  // Connected star-tipped antennae rising from the top shoulders (drawn slightly behind front rim)
  [-1, 1].forEach((side, idx) => {
    const sway = Math.sin(elapsed * 2.4 + idx * 1.7) * 0.045;
    drawConnectedAntenna(
      ctx,
      side as -1 | 1,
      rx,
      ry,
      w,
      frontZ + thickness * 0.14,
      rotX,
      rotY,
      rotZ,
      sway,
    );
  });

  // Multi-layer extruded 3D side slices (back to front)
  const slices = 14;
  for (let i = slices; i >= 0; i--) {
    const t = i / slices;
    const z = t * thickness + frontZ;
    traceProjectedHex(ctx, outerHex, z, rotX, rotY, rotZ);
    if (i === 0) {
      const grad = ctx.createLinearGradient(-rx, -ry, rx, ry);
      grad.addColorStop(0, "#5BF5CD");
      grad.addColorStop(0.46, "#2AEAB9");
      grad.addColorStop(1, "#18B490");
      ctx.fillStyle = grad;
      ctx.fill();
      ctx.lineWidth = Math.max(1, w * 0.008);
      ctx.strokeStyle = "rgba(203, 239, 235, 0.48)";
      ctx.stroke();
    } else {
      const r = Math.round(12 + (1 - t) * 20);
      const g = Math.round(92 + (1 - t) * 86);
      const b = Math.round(80 + (1 - t) * 64);
      ctx.fillStyle = `rgb(${r},${g},${b})`;
      ctx.fill();
    }
  }

  // Recessed chamfered visor (#061826)
  const visorZ = frontZ + 0.02 * thickness;
  traceProjectedHex(ctx, innerHex, visorZ, rotX, rotY, rotZ);
  const visorGrad = ctx.createLinearGradient(-rx * 0.6, -ry * 0.4, rx * 0.6, ry * 0.4);
  visorGrad.addColorStop(0, "#092133");
  visorGrad.addColorStop(1, "#040F1A");
  ctx.fillStyle = visorGrad;
  ctx.fill();
  ctx.lineWidth = Math.max(1, w * 0.008);
  ctx.strokeStyle = "rgba(203, 239, 235, 0.14)";
  ctx.stroke();

  // Diagonal subtle glass glint sweep on visor
  ctx.save();
  traceProjectedHex(ctx, innerHex, visorZ, rotX, rotY, rotZ);
  ctx.clip();
  const glintOffset = ((elapsed * 0.36) % 3.0) - 1.2;
  ctx.translate(glintOffset * rx * 1.4, 0);
  ctx.rotate(-0.55);
  const glintGrad = ctx.createLinearGradient(-rx * 0.18, 0, rx * 0.18, 0);
  glintGrad.addColorStop(0, "rgba(203,239,235,0)");
  glintGrad.addColorStop(0.5, "rgba(203,239,235,0.085)");
  glintGrad.addColorStop(1, "rgba(203,239,235,0)");
  ctx.fillStyle = glintGrad;
  ctx.fillRect(-rx * 0.18, -ry * 1.5, rx * 0.36, ry * 3);
  ctx.restore();

  // Eyes & Mouth projected on visor plane (matched to desklet-main-vector.svg)
  const eyeOffX = s.gazeX * rx * 0.11;
  const eyeOffY = s.gazeY * ry * 0.09;
  const eyeCenter = project3D(0, -ry * 0.05, visorZ - 2, rotX, rotY, rotZ);
  ctx.save();
  ctx.translate(eyeCenter.x + eyeOffX, eyeCenter.y + eyeOffY);
  ctx.rotate(rotZ * 0.4);

  const ex = rx * 0.315;
  const eyeW = rx * 0.195;
  const eyeH = s.blinkOpen ? ry * 0.34 : ry * 0.04;
  const effectiveExpr: MascotExpression = s.propBreak > 0.5 ? "pet" : s.expression;

  const drawPillEyeWithHighlights = (sx: number, h: number) => {
    ctx.fillStyle = "#2AEAB9";
    ctx.beginPath();
    ctx.roundRect(sx - eyeW / 2, -h / 2, eyeW, h, eyeW / 2);
    ctx.fill();
    if (s.blinkOpen) {
      // Signature dual square highlights from desklet-main.png / SVG
      const bigSize = eyeW * 0.30;
      const smallSize = eyeW * 0.17;
      ctx.fillStyle = "#F2EEEE";
      ctx.beginPath();
      ctx.roundRect(
        sx - eyeW * 0.31,
        -h * 0.32,
        bigSize,
        bigSize,
        Math.max(1.2, bigSize * 0.26),
      );
      ctx.fill();
      ctx.fillStyle = "rgba(203, 239, 235, 0.92)";
      ctx.beginPath();
      ctx.roundRect(
        sx + eyeW * 0.02,
        -h * 0.32 + bigSize * 1.02,
        smallSize,
        smallSize,
        Math.max(0.8, smallSize * 0.22),
      );
      ctx.fill();
    }
  };

  ctx.strokeStyle = "#2AEAB9";
  ctx.fillStyle = "#2AEAB9";
  ctx.lineCap = "round";

  if (effectiveExpr === "celebrate") {
    ctx.lineWidth = Math.max(2.6, w * 0.024);
    [-ex, ex].forEach((sx) => {
      ctx.beginPath();
      ctx.moveTo(sx - eyeW * 0.58, ry * 0.04);
      ctx.quadraticCurveTo(sx, -ry * 0.16, sx + eyeW * 0.58, ry * 0.04);
      ctx.stroke();
    });
    ctx.fillStyle = "rgba(42, 234, 185, 0.22)";
    ctx.beginPath();
    ctx.ellipse(-ex * 1.18, ry * 0.18, eyeW * 0.56, eyeW * 0.28, 0, 0, Math.PI * 2);
    ctx.ellipse(ex * 1.18, ry * 0.18, eyeW * 0.56, eyeW * 0.28, 0, 0, Math.PI * 2);
    ctx.fill();
  } else if (effectiveExpr === "pet") {
    ctx.lineWidth = Math.max(2.6, w * 0.024);
    [-ex, ex].forEach((sx) => {
      ctx.beginPath();
      ctx.moveTo(sx - eyeW * 0.58, -ry * 0.03);
      ctx.quadraticCurveTo(sx, ry * 0.14, sx + eyeW * 0.58, -ry * 0.03);
      ctx.stroke();
    });
    ctx.fillStyle = "rgba(255, 160, 175, 0.22)";
    ctx.beginPath();
    ctx.ellipse(-ex * 1.18, ry * 0.18, eyeW * 0.56, eyeW * 0.28, 0, 0, Math.PI * 2);
    ctx.ellipse(ex * 1.18, ry * 0.18, eyeW * 0.56, eyeW * 0.28, 0, 0, Math.PI * 2);
    ctx.fill();
  } else if (effectiveExpr === "wink") {
    drawPillEyeWithHighlights(-ex, eyeH);
    ctx.strokeStyle = "#2AEAB9";
    ctx.lineWidth = Math.max(2.6, w * 0.024);
    ctx.beginPath();
    ctx.moveTo(ex - eyeW * 0.58, 0);
    ctx.quadraticCurveTo(ex, -ry * 0.14, ex + eyeW * 0.58, 0);
    ctx.stroke();
  } else {
    const h = effectiveExpr === "excited" ? eyeH * 1.12 : eyeH;
    drawPillEyeWithHighlights(-ex, h);
    drawPillEyeWithHighlights(ex, h);
  }

  // Warm rounded smile curve matched to blueprint
  ctx.strokeStyle = "#2AEAB9";
  ctx.lineWidth = Math.max(2.1, w * 0.017);
  ctx.beginPath();
  const smileW = s.isHovering || effectiveExpr !== "neutral" ? rx * 0.165 : rx * 0.135;
  ctx.moveTo(-smileW, ry * 0.21);
  ctx.quadraticCurveTo(
    0,
    ry * (s.isHovering || effectiveExpr !== "neutral" ? 0.34 : 0.305),
    smileW,
    ry * 0.21,
  );
  ctx.stroke();
  ctx.restore();

  // PROP: Over-ear Headphones (Focus mode)
  if (s.propHeadphones > 0.02) {
    ctx.save();
    ctx.globalAlpha = s.propHeadphones;
    const sc = 0.85 + 0.15 * s.propHeadphones;
    ctx.scale(sc, sc);
    ctx.strokeStyle = "#173247";
    ctx.lineWidth = Math.max(6, w * 0.065);
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.arc(0, -ry * 0.05, rx * 1.04, Math.PI * 1.06, Math.PI * 1.94);
    ctx.stroke();
    ctx.strokeStyle = "rgba(203, 239, 235, 0.3)";
    ctx.lineWidth = Math.max(1.5, w * 0.012);
    ctx.beginPath();
    ctx.arc(0, -ry * 0.05, rx * 1.07, Math.PI * 1.15, Math.PI * 1.85);
    ctx.stroke();
    [-1, 1].forEach((side) => {
      ctx.fillStyle = "#173247";
      ctx.strokeStyle = "#2AEAB9";
      ctx.lineWidth = Math.max(1.5, w * 0.012);
      ctx.beginPath();
      ctx.roundRect(side * rx * 0.92 - w * 0.075, -ry * 0.25, w * 0.15, ry * 0.56, w * 0.06);
      ctx.fill();
      ctx.stroke();
    });
    ctx.restore();
  }

  // PROP: Floating Water Droplet + Mini Bubbles (Water mode)
  if (s.propWater > 0.02) {
    ctx.save();
    ctx.globalAlpha = s.propWater;
    const dxp = rx * 1.15;
    const dyp = -ry * 0.2 + Math.sin(elapsed * 3) * 6;
    ctx.translate(dxp, dyp);
    const dr = w * 0.11;
    ctx.fillStyle = "#2AEAB9";
    ctx.beginPath();
    ctx.moveTo(0, -dr * 1.25);
    ctx.bezierCurveTo(dr, -dr * 0.2, dr, dr, 0, dr);
    ctx.bezierCurveTo(-dr, dr, -dr, -dr * 0.2, 0, -dr * 1.25);
    ctx.fill();
    ctx.fillStyle = "#CBEFEB";
    ctx.beginPath();
    ctx.arc(-dr * 0.25, dr * 0.15, dr * 0.22, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = "rgba(203, 239, 235, 0.7)";
    ctx.lineWidth = 1.4;
    ctx.beginPath();
    ctx.arc(dr * 0.9, -dr * 1.1 - ((elapsed * 18) % 18), dr * 0.25, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }

  // PROP: Steamy Mug (Break mode)
  if (s.propBreak > 0.02) {
    ctx.save();
    ctx.globalAlpha = s.propBreak;
    const mxp = rx * 1.12;
    const myp = ry * 0.15 + Math.sin(elapsed * 2.2) * 4;
    ctx.translate(mxp, myp);
    const mw = w * 0.19;
    const mh = w * 0.17;
    ctx.strokeStyle = "#CBEFEB";
    ctx.lineWidth = Math.max(2, w * 0.018);
    ctx.beginPath();
    ctx.arc(mw * 0.45, 0, mh * 0.28, -Math.PI / 2, Math.PI / 2);
    ctx.stroke();
    ctx.fillStyle = "#E9F5F2";
    ctx.beginPath();
    ctx.roundRect(-mw * 0.5, -mh * 0.5, mw, mh, w * 0.035);
    ctx.fill();
    ctx.strokeStyle = "rgba(203, 239, 235, 0.65)";
    ctx.lineWidth = 1.6;
    ctx.lineCap = "round";
    [-0.18, 0.18].forEach((off, idx) => {
      const sy = (elapsed * 16 + idx * 8) % 16;
      ctx.beginPath();
      ctx.moveTo(mw * off, -mh * 0.62 - sy * 0.35);
      ctx.quadraticCurveTo(
        mw * (off + 0.18),
        -mh * 0.85 - sy * 0.35,
        mw * off,
        -mh * 1.1 - sy * 0.35,
      );
      ctx.stroke();
    });
    ctx.restore();
  }

  ctx.restore(); // end mascot transform

  // Sparkle / Trail Particles
  for (let i = s.particles.length - 1; i >= 0; i--) {
    const p = s.particles[i];
    p.life += dt;
    if (p.life >= p.maxLife) {
      s.particles.splice(i, 1);
      continue;
    }
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    p.vy += 90 * dt;
    const alpha = 1 - p.life / p.maxLife;
    if (p.kind === "spark") {
      drawSparkDiamond(ctx, p.x, p.y, p.size * alpha, p.color, alpha);
    } else {
      ctx.fillStyle = p.color;
      ctx.globalAlpha = alpha * 0.65;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.size * alpha, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
    }
  }

  ctx.restore();
}
