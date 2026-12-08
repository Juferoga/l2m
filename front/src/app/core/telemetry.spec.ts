import { HttpErrorResponse } from '@angular/common/http';
import { ApplicationRef } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import { API } from './api';
import { ERRORS_PER_TYPE, TELEMETRY_BATCH_SIZE, TELEMETRY_EVENTS, TELEMETRY_MAX_PENDING, Telemetry, errorType, interactionToNextPaint, pageName } from './telemetry';

describe('Telemetry', () => {
  let telemetry: Telemetry;
  let fetchSpy: ReturnType<typeof vi.fn>;

  beforeEach(() => {
    fetchSpy = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));
    vi.stubGlobal('fetch', fetchSpy);
    TestBed.configureTestingModule({ providers: [provideRouter([])] });
    telemetry = TestBed.inject(Telemetry);
    telemetry.authorize(true);
  });

  afterEach(() => vi.unstubAllGlobals());

  it('keeps events while the session is unknown and sends nothing until it is confirmed', () => {
    const fresh = TestBed.runInInjectionContext(() => new Telemetry());
    fresh.track('page_view');
    fresh.flush(true);
    expect(fetchSpy).not.toHaveBeenCalled();
    expect(fresh.pending.length).toBe(1);
    fresh.authorize(true);
    fresh.flush();
    expect(fetchSpy).toHaveBeenCalledTimes(1);
  });

  it('drops everything without a session, so public pages never get a 401', () => {
    telemetry.track('page_view');
    telemetry.authorize(false);
    expect(telemetry.pending.length).toBe(0);
    telemetry.track('page_view');
    telemetry.vital('LCP', 900);
    telemetry.flush(true);
    expect(telemetry.pending.length).toBe(0);
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('caps what it holds while waiting for the session', () => {
    const fresh = TestBed.runInInjectionContext(() => new Telemetry());
    for (let index = 0; index < TELEMETRY_MAX_PENDING + 50; index++) fresh.track('page_view');
    expect(fresh.pending.length).toBe(TELEMETRY_MAX_PENDING);
  });

  it('derives page names from urls', () => {
    expect(pageName('/')).toBe('inicio');
    expect(pageName('/#lenguajes')).toBe('inicio');
    expect(pageName('/ingresar?volver=%2Fmigrar')).toBe('ingresar');
    expect(pageName('/migrar')).toBe('migrar');
    expect(pageName('/migrar/proyecto')).toBe('migrar-proyecto');
    expect(pageName('/historial')).toBe('historial');
    expect(pageName('/historial/20261204-1a2b3c4d5e6f7a8b')).toBe('detalle');
    expect(pageName('/historial/proyectos')).toBe('historial-proyectos');
    expect(pageName('/historial/proyectos/P20261204-1a2b3c4d5e6f7a8b')).toBe('proyecto');
    expect(pageName('/reglas?x=1')).toBe('reglas');
    expect(pageName('/admin/usuarios?q=ana')).toBe('usuarios');
  });

  it('buffers events until flush', () => {
    telemetry.track('page_view');
    telemetry.api('GET /api/migrations', 12.6);
    telemetry.vital('LCP', 812.34567);
    expect(fetchSpy).not.toHaveBeenCalled();
    expect(telemetry.pending).toEqual([
      { type: 'event', name: 'page_view', page: 'migrar' },
      { type: 'api', route: 'GET /api/migrations', value: 13 },
      { type: 'vital', name: 'LCP', value: 812.346 },
    ]);
  });

  it('never measures its own endpoint', () => {
    telemetry.api(`POST ${API.telemetry}`, 5);
    expect(telemetry.pending.length).toBe(0);
  });

  it('flushes in batches and empties the buffer', () => {
    for (let index = 0; index < TELEMETRY_BATCH_SIZE + 20; index++) telemetry.track('page_view');
    telemetry.flush();
    expect(fetchSpy).toHaveBeenCalledTimes(1);
    const [url, init] = fetchSpy.mock.calls[0] as [string, RequestInit];
    expect(url).toBe(API.telemetry);
    expect(JSON.parse(init.body as string).events.length).toBe(TELEMETRY_BATCH_SIZE);
    expect(telemetry.pending.length).toBe(20);
  });

  it('uses sendBeacon when the page is hidden', () => {
    const beacon = vi.fn().mockReturnValue(true);
    Object.defineProperty(navigator, 'sendBeacon', { value: beacon, configurable: true });
    telemetry.track('copy_output');
    telemetry.flush(true);
    expect(beacon).toHaveBeenCalledWith(API.telemetry, expect.any(Blob));
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it('sends every pending batch by beacon when leaving', () => {
    const beacon = vi.fn().mockReturnValue(true);
    Object.defineProperty(navigator, 'sendBeacon', { value: beacon, configurable: true });
    for (let index = 0; index < TELEMETRY_BATCH_SIZE * 2 + 1; index++) telemetry.track('page_view');
    telemetry.flush(true);
    expect(beacon).toHaveBeenCalledTimes(3);
    expect(telemetry.pending.length).toBe(0);
  });

  it('falls back to fetch when the beacon is refused', () => {
    Object.defineProperty(navigator, 'sendBeacon', { value: vi.fn().mockReturnValue(false), configurable: true });
    telemetry.track('copy_output');
    telemetry.flush(true);
    expect(fetchSpy).toHaveBeenCalledTimes(1);
  });

  it('drops values the api would reject', () => {
    telemetry.vital('LCP', -1);
    telemetry.vital('LCP', Number.NaN);
    telemetry.vital('page_ready', 600_001);
    expect(telemetry.pending.length).toBe(0);
  });

  it('keeps the event allowlist closed and unique', () => {
    expect(new Set(TELEMETRY_EVENTS).size).toBe(TELEMETRY_EVENTS.length);
    expect(TELEMETRY_EVENTS.every((name) => /^[a-z_]+$/.test(name))).toBe(true);
  });
});

describe('Telemetry funnel', () => {
  let now = 0;

  beforeEach(() => {
    now = 1000;
    vi.spyOn(performance, 'now').mockImplementation(() => now);
    TestBed.configureTestingModule({ providers: [provideRouter([])] });
  });

  afterEach(() => vi.restoreAllMocks());

  it('measures submit to terminal status once', () => {
    const telemetry = TestBed.inject(Telemetry);
    const finish = telemetry.stopwatch('migrate');
    now = 1800;
    finish('running');
    now = 2450.5;
    finish('done');
    now = 9000;
    finish('failed');
    expect(telemetry.pending).toEqual([{ type: 'vital', name: 'migrate_duration_done', value: 1450.5 }]);
  });

  it('labels failed projects by name', () => {
    const telemetry = TestBed.inject(Telemetry);
    const finish = telemetry.stopwatch('project');
    now = 4000;
    finish('failed');
    expect(telemetry.pending).toEqual([{ type: 'vital', name: 'project_duration_failed', value: 3000 }]);
  });
});

describe('Telemetry errors', () => {
  beforeEach(() => TestBed.configureTestingModule({ providers: [provideRouter([])] }));

  it('classifies errors by type only', () => {
    expect(errorType(new TypeError('x'))).toBe('type');
    expect(errorType(new ReferenceError('x'))).toBe('reference');
    expect(errorType(new RangeError('x'))).toBe('range');
    expect(errorType(new SyntaxError('x'))).toBe('syntax');
    expect(errorType(new TypeError('Failed to fetch dynamically imported module: /chunk-ABC.js'))).toBe('chunk');
    expect(errorType(new HttpErrorResponse({ status: 500 }))).toBe('http');
    expect(errorType(new DOMException('x', 'AbortError'))).toBe('dom');
    expect(errorType(new Error('x'))).toBe('other');
    expect(errorType('texto suelto')).toBe('unknown');
    expect(errorType(undefined)).toBe('unknown');
  });

  it('aggregates without message or stack and caps each type per session', () => {
    const telemetry = TestBed.inject(Telemetry);
    for (let index = 0; index < ERRORS_PER_TYPE + 3; index++) telemetry.error(new TypeError(`fallo con ana@ejemplo.test ${index}`));
    telemetry.error('rechazo');
    const body = JSON.stringify(telemetry.pending);
    expect(telemetry.pending.filter((event) => event.name === 'js_error_type').length).toBe(ERRORS_PER_TYPE);
    expect(telemetry.pending.at(-1)).toEqual({ type: 'event', name: 'js_error_unknown', page: 'migrar' });
    expect(body).not.toContain('ana@ejemplo.test');
    expect(body).not.toContain('fallo');
    expect(body).not.toContain('rechazo');
  });
});

describe('Telemetry web vitals', () => {
  const observers = new Map<string, (entries: PerformanceEntry[]) => void>();
  const options = new Map<string, PerformanceObserverInit>();

  class FakeObserver {
    constructor(private readonly callback: PerformanceObserverCallback) {}

    observe(init: PerformanceObserverInit): void {
      const type = init.type ?? '';
      options.set(type, init);
      observers.set(type, (entries) => this.callback({ getEntries: () => entries } as PerformanceObserverEntryList, this as unknown as PerformanceObserver));
    }

    disconnect(): void {}
  }

  const entry = (values: Record<string, unknown>) => values as unknown as PerformanceEntry;

  beforeEach(() => {
    observers.clear();
    options.clear();
    vi.stubGlobal('PerformanceObserver', FakeObserver);
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response(null, { status: 204 })));
    Object.defineProperty(navigator, 'sendBeacon', { value: vi.fn().mockReturnValue(true), configurable: true });
    TestBed.configureTestingModule({ providers: [provideRouter([])] });
  });

  afterEach(() => vi.unstubAllGlobals());

  it('observes every vital with buffered entries', () => {
    TestBed.inject(Telemetry).start();
    expect([...observers.keys()].sort()).toEqual(['event', 'first-input', 'largest-contentful-paint', 'layout-shift', 'paint']);
    expect(options.get('event')).toEqual(expect.objectContaining({ buffered: true, durationThreshold: 16 }));
  });

  it('reports FCP at once and LCP, CLS and INP when the page is hidden', () => {
    const telemetry = TestBed.inject(Telemetry);
    const sent: unknown[] = [];
    vi.spyOn(telemetry, 'flush').mockImplementation(() => sent.push(...telemetry.pending));
    telemetry.start();

    observers.get('paint')?.([entry({ name: 'first-paint', startTime: 90 }), entry({ name: 'first-contentful-paint', startTime: 120 })]);
    observers.get('largest-contentful-paint')?.([entry({ startTime: 300 }), entry({ startTime: 640 })]);
    observers.get('layout-shift')?.([
      entry({ startTime: 100, value: 0.05, hadRecentInput: false }),
      entry({ startTime: 400, value: 0.04, hadRecentInput: false }),
      entry({ startTime: 500, value: 0.5, hadRecentInput: true }),
      entry({ startTime: 3000, value: 0.02, hadRecentInput: false }),
    ]);
    observers.get('event')?.([
      entry({ interactionId: 1, duration: 40 }),
      entry({ interactionId: 1, duration: 96 }),
      entry({ interactionId: 2, duration: 24 }),
      entry({ interactionId: 0, duration: 900 }),
    ]);
    expect(telemetry.pending.map((event) => event.name)).toEqual(['FCP']);

    dispatchEvent(new Event('pagehide'));
    dispatchEvent(new Event('pagehide'));

    expect(telemetry.pending.filter((event) => event.type === 'vital')).toEqual([
      { type: 'vital', name: 'FCP', value: 120 },
      { type: 'vital', name: 'LCP', value: 640 },
      { type: 'vital', name: 'CLS', value: 0.09 },
      { type: 'vital', name: 'INP', value: 96 },
    ]);
    expect(sent.length).toBeGreaterThan(0);
  });

  it('picks the 98th percentile interaction', () => {
    expect(interactionToNextPaint([])).toBeNull();
    expect(interactionToNextPaint([10, 300, 20])).toBe(300);
    const many = Array.from({ length: 100 }, (_, index) => index + 1);
    expect(interactionToNextPaint(many)).toBe(98);
  });

  it('measures page_ready from navigation start to a stable app', async () => {
    const router = TestBed.inject(Router);
    const telemetry = TestBed.inject(Telemetry);
    router.resetConfig([{ path: 'reglas', children: [] }]);
    telemetry.start();
    await router.navigateByUrl('/reglas');
    await TestBed.inject(ApplicationRef).whenStable();
    const ready = telemetry.pending.find((event) => event.name === 'page_ready');
    expect(ready).toEqual({ type: 'vital', name: 'page_ready', page: 'reglas', value: expect.any(Number) });
  });
});
