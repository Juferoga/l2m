import { DOCUMENT } from '@angular/common';
import { Injectable, inject } from '@angular/core';

export type FaviconState = 'idle' | 'busy' | 'done' | 'failed';

const SIZE = 64;
const TICK_MS = 120;
export const CYCLE_MS = 6000;
export const SPIN_MS = 1000;
const RESULT_MS = 5000;
export const LEFT = [18, 10, 34];
export const RIGHT = [22, 32, 42];
const BADGE: Partial<Record<FaviconState, string>> = { done: '#3fb37f', failed: '#e5534b' };

@Injectable({ providedIn: 'root' })
export class Favicon {
  private readonly document = inject(DOCUMENT);
  private context: CanvasRenderingContext2D | null = null;
  private link: HTMLLinkElement | null = null;
  private state: FaviconState = 'idle';
  private timer = 0;

  start(): void {
    if (this.context) return;
    const canvas = this.document.createElement('canvas');
    canvas.width = SIZE;
    canvas.height = SIZE;
    this.context = canvas.getContext('2d');
    if (!this.context) return;
    this.document.querySelectorAll('link[rel~="icon"]').forEach((icon) => icon.remove());
    this.link = this.document.createElement('link');
    this.link.rel = 'icon';
    this.link.type = 'image/png';
    this.document.head.appendChild(this.link);
    this.document.addEventListener('visibilitychange', () => {
      if (this.document.visibilityState === 'visible' && (this.state === 'done' || this.state === 'failed')) this.set('idle');
    });
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.draw(performance.now(), still);
    if (!still) this.timer = window.setInterval(() => this.draw(performance.now(), false), TICK_MS);
  }

  set(state: FaviconState): void {
    this.state = state;
    if (this.context) this.draw(performance.now(), !this.timer);
    if (BADGE[state] && this.document.visibilityState === 'visible') {
      window.setTimeout(() => this.state === state && this.set('idle'), RESULT_MS);
    }
  }

  private draw(now: number, still: boolean): void {
    const ctx = this.context;
    if (!ctx || !this.link) return;
    const phase = still ? 1 : (1 - Math.cos(((now % CYCLE_MS) / CYCLE_MS) * Math.PI * 2)) / 2;
    const order = this.state === 'busy' ? 1 : phase;

    ctx.clearRect(0, 0, SIZE, SIZE);
    ctx.fillStyle = '#0e0e0e';
    ctx.beginPath();
    ctx.arc(32, 32, 32, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 4.5;
    ctx.lineJoin = 'round';
    ctx.lineCap = 'round';
    for (const [index, target] of RIGHT.entries()) {
      const start = LEFT[index] + (target - LEFT[index]) * order;
      ctx.beginPath();
      ctx.moveTo(12, start);
      ctx.lineTo(24, start);
      ctx.lineTo(33, target);
      ctx.lineTo(52, target);
      ctx.stroke();
    }

    if (this.state === 'busy') {
      const angle = ((now % SPIN_MS) / SPIN_MS) * Math.PI * 2;
      ctx.strokeStyle = '#6ea8dc';
      ctx.lineWidth = 5;
      ctx.beginPath();
      ctx.arc(32, 32, 28.5, angle, angle + Math.PI * 1.2);
      ctx.stroke();
    }

    const badge = BADGE[this.state];
    if (badge) {
      ctx.fillStyle = '#0e0e0e';
      ctx.beginPath();
      ctx.arc(50, 50, 14, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = badge;
      ctx.beginPath();
      ctx.arc(50, 50, 10, 0, Math.PI * 2);
      ctx.fill();
    }

    this.link.href = ctx.canvas.toDataURL('image/png');
  }
}
