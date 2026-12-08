import { DOCUMENT } from '@angular/common';
import { HttpErrorResponse } from '@angular/common/http';
import { DestroyRef, Injectable, InjectionToken, computed, inject, isDevMode, signal } from '@angular/core';
import { NavigationEnd, Router } from '@angular/router';
import { filter } from 'rxjs';
import { GOATCOUNTER_ENDPOINT } from './goatcounter';
import { type JobStatus, type Role, SOURCE_LANGUAGES, type SurveyOutcome, type SourceLanguage, TARGET_LANGUAGES, type TargetLanguage } from './models';
import { pageName } from './telemetry';

export const GOATCOUNTER_SCRIPT = 'https://gc.zgo.at/count.js';
export const GOATCOUNTER_SETTINGS = '{"no_onload": true}';
export const OPT_OUT_KEY = 'mg.analytics.optout';
export const ONCE_KEY = 'mg.analytics.once';
export const QUEUE_LIMIT = 50;

export const GOATCOUNTER_SITE = new InjectionToken<string | null>('GOATCOUNTER_SITE', { factory: () => (isDevMode() ? null : GOATCOUNTER_ENDPOINT) });

export const API_ERROR_CODES = [
  'validation_error',
  'not_found',
  'busy',
  'unavailable',
  'sample_not_found',
  'sample_not_downloadable',
  'idempotency_in_progress',
  'idempotency_key_reused',
  'last_admin',
  'admin_pinned',
  'reveal_forbidden',
  'survey_not_due',
  'survey_target_not_found',
  'survey_target_not_done',
  'invalid_archive',
  'invalid_multipart',
  'payload_too_large',
  'zip_invalid',
  'zip_empty',
  'zip_too_large',
  'zip_uncompressed_too_large',
  'zip_too_many_entries',
  'zip_file_too_large',
  'zip_file_too_many_lines',
  'zip_ratio',
  'zip_path',
  'zip_depth',
  'zip_symlink',
  'zip_encrypted',
  'zip_duplicate',
  'zip_control_chars',
  'zip_bidi',
  'zip_sources_too_large',
  'zip_files_json_too_large',
] as const;

export type ApiErrorCode = (typeof API_ERROR_CODES)[number];
export type RunOutcome = Extract<JobStatus, 'done' | 'failed'>;
export type Pair = `${SourceLanguage}-${TargetLanguage}`;
export type DownloadKind = 'archivo' | 'proyecto';

export const HELP_SCREENS = ['migrar', 'migrar-proyecto', 'historial', 'historial-proyectos', 'detalle', 'proyecto', 'reglas', 'metricas', 'usuarios'] as const;

export type HelpScreen = (typeof HELP_SCREENS)[number];

export type AnalyticsEvent =
  | `migrar/enviar/${Pair}`
  | `migrar/terminado/${RunOutcome}`
  | 'migrar/cache'
  | `proyecto/enviar/${Pair}`
  | `proyecto/terminado/${RunOutcome}`
  | 'proyecto/cache'
  | `ejemplo/${DownloadKind}/${SourceLanguage}`
  | 'ejemplo/descargar'
  | 'ejemplo/github'
  | `descargar/${DownloadKind}`
  | 'descargar/reporte'
  | 'copiar-resultado'
  | `regla/ver/${SourceLanguage}`
  | 'trazabilidad/abrir'
  | 'trazabilidad/catalogo'
  | `error/${ApiErrorCode | 'otro'}`
  | 'login'
  | 'logout'
  | `rol/${Role}`
  | 'grafana/abrir'
  | `ayuda/${HelpScreen}`
  | `encuesta/ces/${SurveyOutcome}`;

const sources = SOURCE_LANGUAGES.map((option) => option.value);
const pairs = sources.flatMap((source) => TARGET_LANGUAGES.map((target) => `${source}-${target.value}`));
const kinds: DownloadKind[] = ['archivo', 'proyecto'];
const outcomes: RunOutcome[] = ['done', 'failed'];
const roles: Role[] = ['admin', 'migrador', 'auditor'];
const surveyOutcomes: SurveyOutcome[] = ['answered', 'dismissed'];

export const ANALYTICS_EVENTS: readonly AnalyticsEvent[] = [
  ...pairs.map((pair) => `migrar/enviar/${pair}`),
  ...outcomes.map((outcome) => `migrar/terminado/${outcome}`),
  'migrar/cache',
  ...pairs.map((pair) => `proyecto/enviar/${pair}`),
  ...outcomes.map((outcome) => `proyecto/terminado/${outcome}`),
  'proyecto/cache',
  ...kinds.flatMap((kind) => sources.map((source) => `ejemplo/${kind}/${source}`)),
  'ejemplo/descargar',
  'ejemplo/github',
  ...kinds.map((kind) => `descargar/${kind}`),
  'descargar/reporte',
  'copiar-resultado',
  ...sources.map((source) => `regla/ver/${source}`),
  'trazabilidad/abrir',
  'trazabilidad/catalogo',
  ...[...API_ERROR_CODES, 'otro'].map((code) => `error/${code}`),
  'login',
  'logout',
  ...roles.map((role) => `rol/${role}`),
  'grafana/abrir',
  ...HELP_SCREENS.map((screen) => `ayuda/${screen}`),
  ...surveyOutcomes.map((outcome) => `encuesta/ces/${outcome}`),
] as AnalyticsEvent[];

const known = new Set<string>(ANALYTICS_EVENTS);

export function isAnalyticsEvent(value: unknown): value is AnalyticsEvent {
  return typeof value === 'string' && known.has(value);
}

export function apiErrorCode(error: unknown): ApiErrorCode | 'otro' | null {
  if (!(error instanceof HttpErrorResponse)) return null;
  const code = (error.error as { error?: unknown } | null)?.error;
  if (typeof code !== 'string') return null;
  return (API_ERROR_CODES as readonly string[]).includes(code) ? (code as ApiErrorCode) : 'otro';
}

const STATIC_SEGMENTS = new Set(['migrar', 'proyecto', 'historial', 'proyectos', 'reglas', 'metricas', 'admin', 'usuarios', 'ingresar', 'privacidad']);

export function analyticsPath(url: string): string {
  const segments = url
    .split(/[?#]/)[0]
    .split('/')
    .filter(Boolean)
    .map((segment) => (STATIC_SEGMENTS.has(segment) ? segment : ':id'));
  return `/${segments.join('/')}`;
}

const TITLES: Readonly<Record<string, string>> = {
  inicio: 'Inicio',
  ingresar: 'Ingresar',
  migrar: 'Migrar',
  'migrar-proyecto': 'Migrar proyecto',
  historial: 'Historial',
  detalle: 'Detalle de migración',
  'historial-proyectos': 'Proyectos',
  proyecto: 'Detalle de proyecto',
  reglas: 'Reglas',
  metricas: 'Métricas',
  usuarios: 'Usuarios',
  privacidad: 'Privacidad',
};

export function analyticsTitle(url: string): string {
  return TITLES[pageName(analyticsPath(url))] ?? 'Legacy2Modern';
}

export type BrowserBlocker = 'dnt' | 'gpc';
export type Blocker = 'dev' | BrowserBlocker | 'optout';

export function browserBlocker(nav: Navigator = navigator): BrowserBlocker | null {
  if (nav.doNotTrack === '1') return 'dnt';
  if ((nav as Navigator & { globalPrivacyControl?: boolean }).globalPrivacyControl) return 'gpc';
  return null;
}

function readStorage(storage: () => Storage, key: string): string | null {
  try {
    return storage().getItem(key);
  } catch {
    return null;
  }
}

function writeStorage(storage: () => Storage, key: string, value: string | null): void {
  try {
    if (value === null) storage().removeItem(key);
    else storage().setItem(key, value);
  } catch {
    return;
  }
}

interface GoatCounterVars {
  path: string;
  title: string;
  event?: boolean;
  referrer?: string;
}

interface GoatCounter {
  count?: (vars: GoatCounterVars) => void;
}

type ScriptState = 'none' | 'loading' | 'ready' | 'failed';

@Injectable({ providedIn: 'root' })
export class Analytics {
  private readonly endpoint = inject(GOATCOUNTER_SITE);
  private readonly document = inject(DOCUMENT);
  private readonly router = inject(Router);
  private readonly destroyRef = inject(DestroyRef);
  private readonly optedOut = signal(readStorage(() => localStorage, OPT_OUT_KEY) === '1');
  private readonly queue: GoatCounterVars[] = [];
  private script: ScriptState = 'none';
  private started = false;
  private referrer = this.externalReferrer();

  readonly browser = browserBlocker();
  readonly blocker = computed<Blocker | null>(() => (this.endpoint ? (this.browser ?? (this.optedOut() ? 'optout' : null)) : 'dev'));
  readonly active = computed(() => this.blocker() === null);
  readonly optOut = this.optedOut.asReadonly();

  get pending(): readonly GoatCounterVars[] {
    return this.queue;
  }

  start(): void {
    if (this.started) return;
    this.started = true;
    const navigation = this.router.events
      .pipe(filter((event): event is NavigationEnd => event instanceof NavigationEnd))
      .subscribe((event) => this.view(event.urlAfterRedirects));
    this.destroyRef.onDestroy(() => navigation.unsubscribe());
  }

  event(name: AnalyticsEvent): void {
    if (isAnalyticsEvent(name)) this.count({ path: name, title: name, event: true });
  }

  once(name: AnalyticsEvent): void {
    const sent = (readStorage(() => sessionStorage, ONCE_KEY) ?? '').split(',');
    if (sent.includes(name) || !this.started || !this.active()) return;
    writeStorage(() => sessionStorage, ONCE_KEY, [...sent.filter(Boolean), name].join(','));
    this.event(name);
  }

  apiError(error: unknown): void {
    const code = apiErrorCode(error);
    if (code) this.event(`error/${code}`);
  }

  setOptOut(value: boolean): void {
    writeStorage(() => localStorage, OPT_OUT_KEY, value ? '1' : null);
    this.optedOut.set(value);
    if (value) this.queue.length = 0;
  }

  private view(url: string): void {
    const referrer = this.referrer;
    this.referrer = '';
    this.count({ path: analyticsPath(url), title: analyticsTitle(url), referrer });
  }

  private count(vars: GoatCounterVars): void {
    if (!this.started || !this.active() || this.script === 'failed') return;
    const counter = this.counter();
    if (this.script === 'ready' && counter) {
      this.send(counter, vars);
      return;
    }
    if (this.queue.length < QUEUE_LIMIT) this.queue.push(vars);
    this.load();
  }

  private load(): void {
    if (this.script !== 'none' || !this.endpoint) return;
    this.script = 'loading';
    const script = this.document.createElement('script');
    script.async = true;
    script.src = GOATCOUNTER_SCRIPT;
    script.dataset['goatcounter'] = this.endpoint;
    script.dataset['goatcounterSettings'] = GOATCOUNTER_SETTINGS;
    script.addEventListener('load', () => this.ready(), { once: true });
    script.addEventListener('error', () => this.fail(script), { once: true });
    this.document.head.append(script);
  }

  private ready(): void {
    const counter = this.counter();
    if (!counter) {
      this.script = 'failed';
      this.queue.length = 0;
      return;
    }
    this.script = 'ready';
    for (const vars of this.queue.splice(0)) if (this.active()) this.send(counter, vars);
  }

  private fail(script: HTMLScriptElement): void {
    this.script = 'failed';
    this.queue.length = 0;
    script.remove();
  }

  private send(counter: Required<GoatCounter>['count'], vars: GoatCounterVars): void {
    try {
      counter(vars);
    } catch {
      return;
    }
  }

  private counter(): GoatCounter['count'] {
    const goatcounter = (this.document.defaultView as (Window & { goatcounter?: GoatCounter }) | null)?.goatcounter;
    return typeof goatcounter?.count === 'function' ? goatcounter.count.bind(goatcounter) : undefined;
  }

  private externalReferrer(): string {
    try {
      const referrer = new URL(this.document.referrer);
      return referrer.origin === this.document.location.origin ? '' : referrer.origin;
    } catch {
      return '';
    }
  }
}
