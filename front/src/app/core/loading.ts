import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import { EventType, Router } from '@angular/router';
import { type Observable, defer, finalize } from 'rxjs';

export const LOADING_DELAY_MS = 400;
export const LOADING_MIN_VISIBLE_MS = 300;
export const COVER_DELAY_MS = 2500;

export interface HeavyLoad {
  readonly label: string | (() => string);
  readonly detachable?: boolean;
}

interface HeavyEntry {
  readonly load: HeavyLoad;
  readonly end: () => void;
}

const SETTLED = new Set([EventType.NavigationEnd, EventType.NavigationCancel, EventType.NavigationError, EventType.NavigationSkipped]);

@Injectable({ providedIn: 'root' })
export class Loading {
  private readonly shown = signal(false);
  private active = 0;
  private shownAt = 0;
  private showTimer?: ReturnType<typeof setTimeout>;
  private hideTimer?: ReturnType<typeof setTimeout>;
  private navigation: (() => void) | null = null;
  private readonly heavy = signal<readonly HeavyEntry[]>([]);
  private readonly covered = signal(false);
  private coverTimer?: ReturnType<typeof setTimeout>;

  readonly visible = computed(() => this.shown() && !this.covered());
  readonly cover = computed(() => (this.covered() ? (this.heavy().at(-1)?.load ?? null) : null));

  constructor() {
    const subscription = inject(Router).events.subscribe((event) => {
      if (event.type === EventType.NavigationStart) {
        const superseded = this.navigation;
        this.navigation = this.begin();
        superseded?.();
      } else if (SETTLED.has(event.type)) {
        this.navigation?.();
        this.navigation = null;
      }
    });
    inject(DestroyRef).onDestroy(() => {
      subscription.unsubscribe();
      clearTimeout(this.showTimer);
      clearTimeout(this.hideTimer);
      clearTimeout(this.coverTimer);
    });
  }

  begin(load?: HeavyLoad): () => void {
    const end = this.count();
    if (!load) return end;
    const entry: HeavyEntry = { load, end };
    this.heavy.update((entries) => [...entries, entry]);
    if (!this.covered() && this.coverTimer === undefined) {
      this.coverTimer = setTimeout(() => {
        this.coverTimer = undefined;
        this.covered.set(true);
      }, COVER_DELAY_MS);
    }
    return () => {
      end();
      this.drop([entry]);
    };
  }

  release(): void {
    const detached = this.heavy().filter((entry) => entry.load.detachable);
    detached.forEach((entry) => entry.end());
    this.drop(detached);
  }

  private count(): () => void {
    let open = true;
    this.active++;
    clearTimeout(this.hideTimer);
    if (!this.shown() && this.showTimer === undefined) {
      this.showTimer = setTimeout(() => this.show(), LOADING_DELAY_MS);
    }
    return () => {
      if (!open) return;
      open = false;
      this.active--;
      if (this.active === 0) this.settle();
    };
  }

  track<T>(source: Observable<T>, load?: HeavyLoad): Observable<T> {
    return defer(() => source.pipe(finalize(this.begin(load))));
  }

  private drop(entries: readonly HeavyEntry[]): void {
    const remaining = this.heavy().filter((entry) => !entries.includes(entry));
    if (remaining.length === this.heavy().length) return;
    this.heavy.set(remaining);
    if (remaining.length) return;
    clearTimeout(this.coverTimer);
    this.coverTimer = undefined;
    this.covered.set(false);
  }

  private show(): void {
    this.showTimer = undefined;
    this.shownAt = Date.now();
    this.shown.set(true);
  }

  private settle(): void {
    clearTimeout(this.showTimer);
    this.showTimer = undefined;
    if (!this.shown()) return;
    const remaining = this.shownAt + LOADING_MIN_VISIBLE_MS - Date.now();
    this.hideTimer = setTimeout(() => this.shown.set(false), Math.max(0, remaining));
  }
}
