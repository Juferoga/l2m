import { DestroyRef, Injectable, inject, signal } from '@angular/core';
import { EventType, Router } from '@angular/router';
import { type Observable, defer, finalize } from 'rxjs';

export const LOADING_DELAY_MS = 400;
export const LOADING_MIN_VISIBLE_MS = 300;

const SETTLED = new Set([EventType.NavigationEnd, EventType.NavigationCancel, EventType.NavigationError, EventType.NavigationSkipped]);

@Injectable({ providedIn: 'root' })
export class Loading {
  private readonly shown = signal(false);
  private active = 0;
  private shownAt = 0;
  private showTimer?: ReturnType<typeof setTimeout>;
  private hideTimer?: ReturnType<typeof setTimeout>;
  private navigation: (() => void) | null = null;

  readonly visible = this.shown.asReadonly();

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
    });
  }

  begin(): () => void {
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

  track<T>(source: Observable<T>): Observable<T> {
    return defer(() => source.pipe(finalize(this.begin())));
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
