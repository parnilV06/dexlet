/**
 * Lightweight interruptible damped spring used by the procedural 3D mascot.
 */
export class Spring {
  value: number;
  target: number;
  vel: number;
  stiffness: number;
  damping: number;

  constructor(value: number, stiffness = 210, damping = 24) {
    this.value = value;
    this.target = value;
    this.vel = 0;
    this.stiffness = stiffness;
    this.damping = damping;
  }

  set(target: number): void {
    this.target = target;
  }

  snap(value: number): void {
    this.value = value;
    this.target = value;
    this.vel = 0;
  }

  step(dt: number, calm: boolean): void {
    if (calm) {
      this.value = this.target;
      this.vel = 0;
      return;
    }
    const clamped = Math.min(dt, 0.05);
    const force = (this.target - this.value) * this.stiffness;
    const accel = force - this.vel * this.damping;
    this.vel += accel * clamped;
    this.value += this.vel * clamped;
  }
}
