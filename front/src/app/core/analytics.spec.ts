import { HttpErrorResponse } from '@angular/common/http';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import {
  ANALYTICS_EVENTS,
  Analytics,
  GOATCOUNTER_SCRIPT,
  GOATCOUNTER_SITE,
  ONCE_KEY,
  OPT_OUT_KEY,
  analyticsPath,
  analyticsTitle,
  apiErrorCode,
  isAnalyticsEvent,
} from './analytics';
import { GOATCOUNTER_ENDPOINT as DEV_ENDPOINT } from './goatcounter.dev';

const SITE = 'https://legacy2modern.goatcounter.com/count';

type Counter = { count: ReturnType<typeof vi.fn> };
const goat = () => window as unknown as { goatcounter?: Counter };

function script(): HTMLScriptElement | null {
  return document.head.querySelector<HTMLScriptElement>(`script[src="${GOATCOUNTER_SCRIPT}"]`);
}

function setNavigator(key: 'doNotTrack' | 'globalPrivacyControl', value: unknown): void {
  Object.defineProperty(navigator, key, { value, configurable: true });
}

function setup(site: string | null = SITE): Analytics {
  TestBed.configureTestingModule({
    providers: [provideRouter([{ path: '**', children: [] }]), { provide: GOATCOUNTER_SITE, useValue: site }],
  });
  return TestBed.inject(Analytics);
}

describe('analyticsPath', () => {
  it('replaces ids and strips query and hash', () => {
    expect(analyticsPath('/')).toBe('/');
    expect(analyticsPath('/#lenguajes')).toBe('/');
    expect(analyticsPath('/ingresar?volver=%2Fhistorial%2F20261204-1a2b3c4d5e6f7a8b')).toBe('/ingresar');
    expect(analyticsPath('/historial/20261204-1a2b3c4d5e6f7a8b')).toBe('/historial/:id');
    expect(analyticsPath('/historial/20261204-1a2b3c4d')).toBe('/historial/:id');
    expect(analyticsPath('/historial/proyectos/P20261205-1a2b3c4d5e6f7a8b')).toBe('/historial/proyectos/:id');
    expect(analyticsPath('/reglas?regla=COBOL-MOVE')).toBe('/reglas');
    expect(analyticsPath('/admin/usuarios')).toBe('/admin/usuarios');
  });

  it('never lets an unknown segment through', () => {
    expect(analyticsPath('/admin/usuarios/ana@ejemplo.test')).toBe('/admin/usuarios/:id');
    expect(analyticsPath('/PAGOS.cbl')).toBe('/:id');
  });

  it('uses a generic title per route', () => {
    expect(analyticsTitle('/historial/20261204-1a2b3c4d5e6f7a8b')).toBe('Detalle de migración');
    expect(analyticsTitle('/historial/proyectos/P20261205-1a2b3c4d5e6f7a8b')).toBe('Detalle de proyecto');
    expect(analyticsTitle('/privacidad')).toBe('Privacidad');
    expect(analyticsTitle('/desconocida/x')).toBe('Legacy2Modern');
  });
});

describe('analytics events', () => {
  it('accepts only names from the closed list', () => {
    expect(isAnalyticsEvent('migrar/enviar/cobol-java')).toBe(true);
    expect(isAnalyticsEvent('proyecto/terminado/failed')).toBe(true);
    expect(isAnalyticsEvent('error/zip_invalid')).toBe(true);
    expect(isAnalyticsEvent('rol/auditor')).toBe(true);
    expect(isAnalyticsEvent('descargar/reporte')).toBe(true);
    expect(isAnalyticsEvent('ayuda/detalle')).toBe(true);
    expect(isAnalyticsEvent('ayuda/usuarios')).toBe(true);
    expect(isAnalyticsEvent('ayuda/inicio')).toBe(false);
    expect(isAnalyticsEvent('encuesta/ces/answered')).toBe(true);
    expect(isAnalyticsEvent('encuesta/ces/dismissed')).toBe(true);
    expect(isAnalyticsEvent('encuesta/ces/6')).toBe(false);
    expect(isAnalyticsEvent('migrar/enviar/cobol-cobol')).toBe(false);
    expect(isAnalyticsEvent('regla/COBOL-MOVE')).toBe(false);
    expect(isAnalyticsEvent('login/ana@ejemplo.test')).toBe(false);
    expect(isAnalyticsEvent(42)).toBe(false);
  });

  it('keeps the list free of duplicates', () => {
    expect(new Set(ANALYTICS_EVENTS).size).toBe(ANALYTICS_EVENTS.length);
  });

  it('maps api errors to the closed code set', () => {
    const response = (error: unknown) => new HttpErrorResponse({ status: 400, error });
    expect(apiErrorCode(response({ error: 'zip_path', message: 'x' }))).toBe('zip_path');
    expect(apiErrorCode(response({ error: 'algo_nuevo' }))).toBe('otro');
    expect(apiErrorCode(response({ error: 'survey_not_due' }))).toBe('survey_not_due');
    expect(apiErrorCode(response(null))).toBeNull();
    expect(apiErrorCode(new Error('zip_path'))).toBeNull();
  });
});

describe('Analytics', () => {
  beforeEach(() => {
    localStorage.removeItem(OPT_OUT_KEY);
    sessionStorage.removeItem(ONCE_KEY);
  });

  afterEach(() => {
    script()?.remove();
    delete goat().goatcounter;
    setNavigator('doNotTrack', undefined);
    setNavigator('globalPrivacyControl', undefined);
    localStorage.removeItem(OPT_OUT_KEY);
  });

  it('loads count.js once with the manual-count settings', async () => {
    const analytics = setup();
    analytics.start();
    await TestBed.inject(Router).navigateByUrl('/migrar');
    analytics.event('copiar-resultado');

    const tags = document.head.querySelectorAll(`script[src="${GOATCOUNTER_SCRIPT}"]`);
    expect(tags.length).toBe(1);
    const tag = tags[0] as HTMLScriptElement;
    expect(tag.async).toBe(true);
    expect(tag.getAttribute('data-goatcounter')).toBe(SITE);
    expect(JSON.parse(tag.getAttribute('data-goatcounter-settings') ?? '')).toEqual({ no_onload: true });
  });

  it('queues counts until the script is ready, then drains them in order', async () => {
    const analytics = setup();
    analytics.start();
    await TestBed.inject(Router).navigateByUrl('/historial/20261204-1a2b3c4d5e6f7a8b?x=1');
    analytics.event('descargar/archivo');
    expect(analytics.pending.length).toBe(2);

    const count = vi.fn();
    goat().goatcounter = { count };
    script()?.dispatchEvent(new Event('load'));

    expect(analytics.pending.length).toBe(0);
    expect(count.mock.calls.map(([vars]) => vars)).toEqual([
      { path: '/historial/:id', title: 'Detalle de migración', referrer: '' },
      { path: 'descargar/archivo', title: 'descargar/archivo', event: true },
    ]);

    analytics.event('copiar-resultado');
    expect(count).toHaveBeenLastCalledWith({ path: 'copiar-resultado', title: 'copiar-resultado', event: true });
  });

  it('fails silently when the script is blocked', async () => {
    const quiet = [vi.spyOn(console, 'error'), vi.spyOn(console, 'warn'), vi.spyOn(console, 'log')];
    const analytics = setup();
    analytics.start();
    await TestBed.inject(Router).navigateByUrl('/migrar');
    script()?.dispatchEvent(new Event('error'));

    expect(script()).toBeNull();
    expect(analytics.pending.length).toBe(0);
    expect(() => analytics.event('copiar-resultado')).not.toThrow();
    expect(analytics.pending.length).toBe(0);
    expect(script()).toBeNull();
    for (const spy of quiet) expect(spy).not.toHaveBeenCalled();
  });

  it('gives up when the script loads without a counter', async () => {
    const analytics = setup();
    analytics.start();
    analytics.event('copiar-resultado');
    goat().goatcounter = {} as Counter;
    script()?.dispatchEvent(new Event('load'));
    expect(analytics.pending.length).toBe(0);
    expect(() => analytics.event('copiar-resultado')).not.toThrow();
  });

  it.each([
    ['dnt', () => setNavigator('doNotTrack', '1')],
    ['gpc', () => setNavigator('globalPrivacyControl', true)],
    ['optout', () => localStorage.setItem(OPT_OUT_KEY, '1')],
  ])('does not load or count when blocked by %s', async (blocker, block) => {
    block();
    const analytics = setup();
    analytics.start();
    await TestBed.inject(Router).navigateByUrl('/migrar');
    analytics.event('copiar-resultado');

    expect(analytics.blocker()).toBe(blocker);
    expect(script()).toBeNull();
    expect(analytics.pending.length).toBe(0);
  });

  it('never loads in development builds', async () => {
    expect(DEV_ENDPOINT).toBeNull();
    const analytics = setup(DEV_ENDPOINT);
    analytics.start();
    await TestBed.inject(Router).navigateByUrl('/migrar');
    analytics.event('copiar-resultado');

    expect(analytics.blocker()).toBe('dev');
    expect(script()).toBeNull();
  });

  it('resolves no site while Angular runs in dev mode', () => {
    TestBed.configureTestingModule({ providers: [provideRouter([])] });
    expect(TestBed.inject(GOATCOUNTER_SITE)).toBeNull();
    expect(TestBed.inject(Analytics).blocker()).toBe('dev');
  });

  it('ignores counts before start', () => {
    const analytics = setup();
    analytics.event('copiar-resultado');
    expect(script()).toBeNull();
    expect(analytics.pending.length).toBe(0);
  });

  it('stops counting as soon as the user opts out', () => {
    const analytics = setup();
    analytics.start();
    analytics.event('copiar-resultado');
    analytics.setOptOut(true);

    expect(localStorage.getItem(OPT_OUT_KEY)).toBe('1');
    expect(analytics.pending.length).toBe(0);
    const count = vi.fn();
    goat().goatcounter = { count };
    script()?.dispatchEvent(new Event('load'));
    analytics.event('copiar-resultado');
    expect(count).not.toHaveBeenCalled();

    analytics.setOptOut(false);
    expect(localStorage.getItem(OPT_OUT_KEY)).toBeNull();
    analytics.event('copiar-resultado');
    expect(count).toHaveBeenCalledTimes(1);
  });

  it('sends once-per-session events a single time', () => {
    const analytics = setup();
    analytics.start();
    analytics.once('rol/migrador');
    analytics.once('rol/migrador');
    expect(analytics.pending.length).toBe(1);
  });

  it('counts api errors by code only', () => {
    const analytics = setup();
    analytics.start();
    analytics.apiError(new HttpErrorResponse({ status: 400, error: { error: 'zip_bidi', message: 'PAGOS.cbl tiene bidi' } }));
    expect(analytics.pending).toEqual([{ path: 'error/zip_bidi', title: 'error/zip_bidi', event: true }]);
  });
});
