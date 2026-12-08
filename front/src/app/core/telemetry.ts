import { HttpErrorResponse } from '@angular/common/http';
import { ApplicationRef, DestroyRef, Injectable, inject } from '@angular/core';
import { NavigationEnd, NavigationStart, Router } from '@angular/router';
import { API } from './api';
import type { JobStatus } from './models';

export interface TelemetryEvent {
  type: 'event' | 'api' | 'vital';
  name?: string;
  page?: string;
  route?: string;
  value?: number;
}

export const TELEMETRY_BATCH_SIZE = 100;
export const TELEMETRY_FLUSH_MS = 5000;
export const TELEMETRY_MAX_PENDING = 500;
export const TELEMETRY_MAX_VALUE = 600_000;
export const ERRORS_PER_TYPE = 5;
export const INP_MIN_DURATION_MS = 16;

export const ERROR_TYPES = ['type', 'reference', 'range', 'syntax', 'chunk', 'http', 'dom', 'other', 'unknown'] as const;
export type ErrorType = (typeof ERROR_TYPES)[number];

export const TELEMETRY_EVENTS = [
  'page_view',
  'sample_loaded',
  'migrate_submit',
  'copy_output',
  'download_output',
  'project_sample_loaded',
  'project_submit',
  'project_download',
  'idempotency_retry',
  'idempotency_replay',
  ...ERROR_TYPES.map((type) => `js_error_${type}` as const),
] as const;
export type TelemetryName = (typeof TELEMETRY_EVENTS)[number];

export const TELEMETRY_VITALS = [
  'TTFB',
  'FCP',
  'LCP',
  'CLS',
  'INP',
  'page_ready',
  'migrate_duration_done',
  'migrate_duration_failed',
  'project_duration_done',
  'project_duration_failed',
] as const;
export type VitalName = (typeof TELEMETRY_VITALS)[number];

export type Flow = 'migrate' | 'project';

const ERROR_NAMES: Readonly<Record<string, ErrorType>> = {
  TypeError: 'type',
  ReferenceError: 'reference',
  RangeError: 'range',
  SyntaxError: 'syntax',
  ChunkLoadError: 'chunk',
};

const CHUNK_FAILURE = /dynamically imported module|importing a module script failed|error loading dynamically imported/i;

export function errorType(error: unknown): ErrorType {
  if (error instanceof HttpErrorResponse) return 'http';
  if (typeof DOMException !== 'undefined' && error instanceof DOMException) return 'dom';
  if (!(error instanceof Error)) return 'unknown';
  if (CHUNK_FAILURE.test(error.message)) return 'chunk';
  return ERROR_NAMES[error.name] ?? 'other';
}

export function interactionToNextPaint(durations: readonly number[]): number | null {
  if (durations.length === 0) return null;
  const sorted = [...durations].sort((a, b) => b - a);
  return sorted[Math.min(Math.floor(durations.length / 50), sorted.length - 1)];
}

export function pageName(url: string): string {
  const [first, second, third] = url.split(/[?#]/)[0].split('/').filter(Boolean);
  if (!first) return 'inicio';
  if (first === 'migrar' && second === 'proyecto') return 'migrar-proyecto';
  if (first === 'historial' && second === 'proyectos') return third ? 'proyecto' : 'historial-proyectos';
  if (first === 'historial' && second) return 'detalle';
  if (first === 'admin' && second === 'usuarios') return 'usuarios';
  return first;
}

export function keepalivePost(url: string, body: string): void {
  fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body,
    keepalive: true,
  }).catch(() => undefined);
}

export function beacon(url: string, body: string): void {
  if (typeof navigator.sendBeacon === 'function' && navigator.sendBeacon(url, new Blob([body], { type: 'application/json' }))) return;
  keepalivePost(url, body);
}

@Injectable({ providedIn: 'root' })
export class Telemetry {
  private readonly router = inject(Router);
  private readonly destroyRef = inject(DestroyRef);
  private readonly appRef = inject(ApplicationRef);
  private readonly buffer: TelemetryEvent[] = [];
  private readonly errors = new Map<ErrorType, number>();
  private readonly interactions = new Map<number, number>();
  private page = 'migrar';
  private session: boolean | null = null;
  private started = false;
  private finalized = false;
  private navigation = 0;
  private lcp = 0;
  private cls = 0;

  get pending(): readonly TelemetryEvent[] {
    return this.buffer;
  }

  start(): void {
    if (this.started) return;
    this.started = true;
    let navigationStart = 0;
    const navigation = this.router.events.subscribe((event) => {
      if (event instanceof NavigationStart) {
        this.navigation = event.id;
        navigationStart = performance.now();
      }
      if (event instanceof NavigationEnd) {
        this.page = pageName(event.urlAfterRedirects);
        this.track('page_view');
        if (event.id === this.navigation) this.measureReady(event.id, navigationStart);
      }
    });
    this.observeVitals();
    const handle = setInterval(() => this.flush(), TELEMETRY_FLUSH_MS);
    const onHidden = () => {
      if (document.visibilityState === 'hidden') this.leave();
    };
    const onPageHide = () => this.leave();
    addEventListener('visibilitychange', onHidden);
    addEventListener('pagehide', onPageHide);
    this.destroyRef.onDestroy(() => {
      navigation.unsubscribe();
      clearInterval(handle);
      removeEventListener('visibilitychange', onHidden);
      removeEventListener('pagehide', onPageHide);
    });
  }

  authorize(signedIn: boolean): void {
    this.session = signedIn;
    if (!signedIn) this.buffer.length = 0;
  }

  track(name: TelemetryName): void {
    this.push({ type: 'event', name, page: this.page });
  }

  api(route: string, ms: number): void {
    if (route.includes(API.telemetry)) return;
    this.push({ type: 'api', route, value: Math.round(ms) });
  }

  vital(name: VitalName, value: number, page?: string): void {
    if (!Number.isFinite(value) || value < 0 || value > TELEMETRY_MAX_VALUE) return;
    const rounded = Math.round(value * 1000) / 1000;
    this.push(page ? { type: 'vital', name, page, value: rounded } : { type: 'vital', name, value: rounded });
  }

  stopwatch(flow: Flow): (status: JobStatus) => void {
    const startedAt = performance.now();
    let stopped = false;
    return (status) => {
      if (stopped || (status !== 'done' && status !== 'failed')) return;
      stopped = true;
      this.vital(`${flow}_duration_${status}`, performance.now() - startedAt);
    };
  }

  error(error: unknown): void {
    const type = errorType(error);
    const seen = this.errors.get(type) ?? 0;
    if (seen >= ERRORS_PER_TYPE) return;
    this.errors.set(type, seen + 1);
    this.track(`js_error_${type}`);
  }

  flush(useBeacon = false): void {
    if (this.buffer.length === 0 || this.session !== true) return;
    if (!useBeacon) {
      keepalivePost(API.telemetry, this.batch());
      return;
    }
    while (this.buffer.length) beacon(API.telemetry, this.batch());
  }

  private push(event: TelemetryEvent): void {
    if (this.session === false || this.buffer.length >= TELEMETRY_MAX_PENDING) return;
    this.buffer.push(event);
  }

  private batch(): string {
    return JSON.stringify({ events: this.buffer.splice(0, TELEMETRY_BATCH_SIZE) });
  }

  private leave(): void {
    this.finalizeVitals();
    this.flush(true);
  }

  private measureReady(id: number, startedAt: number): void {
    const page = this.page;
    void this.appRef.whenStable().then(() => {
      if (id === this.navigation) this.vital('page_ready', performance.now() - startedAt, page);
    });
  }

  private finalizeVitals(): void {
    if (this.finalized) return;
    this.finalized = true;
    if (this.lcp) this.vital('LCP', this.lcp);
    this.vital('CLS', this.cls);
    const inp = interactionToNextPaint([...this.interactions.values()]);
    if (inp !== null) this.vital('INP', inp);
  }

  private observeVitals(): void {
    const navigation = performance.getEntriesByType?.('navigation')[0] as PerformanceNavigationTiming | undefined;
    if (navigation) this.vital('TTFB', navigation.responseStart);
    this.observe('paint', (entries) =>
      entries.filter((entry) => entry.name === 'first-contentful-paint').forEach((entry) => this.vital('FCP', entry.startTime)),
    );
    this.observe('largest-contentful-paint', (entries) => {
      const last = entries.at(-1);
      if (last) this.lcp = last.startTime;
    });
    let session = 0;
    let first = 0;
    let last = 0;
    this.observe('layout-shift', (entries) => {
      for (const entry of entries as (PerformanceEntry & { value: number; hadRecentInput: boolean })[]) {
        if (entry.hadRecentInput) continue;
        if (session && entry.startTime - last < 1000 && entry.startTime - first < 5000) session += entry.value;
        else {
          session = entry.value;
          first = entry.startTime;
        }
        last = entry.startTime;
        this.cls = Math.max(this.cls, session);
      }
    });
    const interaction = (entries: PerformanceEntryList) => {
      for (const entry of entries as (PerformanceEntry & { interactionId?: number })[]) {
        if (!entry.interactionId) continue;
        this.interactions.set(entry.interactionId, Math.max(entry.duration, this.interactions.get(entry.interactionId) ?? 0));
      }
    };
    this.observe('event', interaction, { durationThreshold: INP_MIN_DURATION_MS });
    this.observe('first-input', interaction);
  }

  private observe(type: string, callback: (entries: PerformanceEntryList) => void, options: Record<string, unknown> = {}): void {
    if (typeof PerformanceObserver === 'undefined') return;
    try {
      new PerformanceObserver((list) => callback(list.getEntries())).observe({ type, buffered: true, ...options });
    } catch {
      return;
    }
  }
}
