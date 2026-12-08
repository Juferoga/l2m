import { Injectable, type Signal, computed, signal } from '@angular/core';

@Injectable({ providedIn: 'root' })
export class RunState {
  private readonly source = signal<Signal<boolean> | null>(null);
  private readonly samples = signal<Signal<boolean> | null>(null);
  private sample: (() => boolean) | null = null;

  readonly busy = computed(() => this.source()?.() ?? false);
  readonly canSample = computed(() => this.samples()?.() ?? false);

  attach(busy: Signal<boolean>, sample?: () => boolean, ready?: Signal<boolean>): () => void {
    this.source.set(busy);
    this.sample = sample ?? null;
    this.samples.set(sample ? (ready ?? signal(true)) : null);
    return () => {
      if (this.source() !== busy) return;
      this.source.set(null);
      this.samples.set(null);
      this.sample = null;
    };
  }

  loadSample(): boolean {
    return this.sample?.() ?? false;
  }
}
