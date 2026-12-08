import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, type TestRequest, provideHttpClientTesting } from '@angular/common/http/testing';
import { type Provider, type Type, signal } from '@angular/core';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { MATERIAL_ANIMATIONS } from '@angular/material/core';
import { MatDialog } from '@angular/material/dialog';
import { provideRouter } from '@angular/router';
import axe from 'axe-core';
import { GOATCOUNTER_SITE } from './core/analytics';
import { type HeavyLoad, Loading } from './core/loading';
import type { MetricsSummary, Role, RuleCatalog, SurveySummary, TourSummary, User } from './core/models';
import { makeJob, makeProject, signInAs } from './core/testing';
import { TOUR_STEPS } from './core/tour';
import { History } from './pages/history/history';
import { JobDetail } from './pages/job-detail/job-detail';
import { Landing } from './pages/landing/landing';
import { Login } from './pages/login/login';
import { Metrics } from './pages/metrics/metrics';
import { MigrateProject } from './pages/migrate-project/migrate-project';
import { Migrate } from './pages/migrate/migrate';
import { Privacy } from './pages/privacy/privacy';
import { ProjectDetail } from './pages/project-detail/project-detail';
import { ProjectHistory } from './pages/project-history/project-history';
import { Rules } from './pages/rules/rules';
import { Users } from './pages/users/users';
import { BrandLoader } from './shared/brand-loader';
import { LoadingScreen } from './shared/loading-screen';
import { PLOTLY_LOADER, type PlotlyApi } from './shared/plot';
import { openProjectNameDialog } from './shared/project-name-dialog';
import { SurveyCard } from './shared/survey-card';
import { TourPopover } from './shared/tour-popover';
import { Shell } from './shell/shell';
import { StatusDialog } from './shell/status-dialog';

const BLOCKING = new Set(['serious', 'critical']);

const NEEDS_REAL_RENDERING = ['color-contrast', 'color-contrast-enhanced', 'link-in-text-block', 'target-size', 'label-content-name-mismatch'];

const job = makeJob();
const failedJob = makeJob({ id: '20261204-00000002', error: 'timeout', result: null }, 'failed');
const project = makeProject();

const catalog: RuleCatalog = {
  engineVersion: '3.0.0',
  rules: [
    {
      id: 'COBOL-MOVE',
      sourceLanguage: 'cobol',
      title: 'MOVE a asignación',
      description: 'Copia un valor a una variable.',
      example: {
        legacy: 'MOVE 1 TO X.',
        java: 'x = 1;',
        node: 'x = 1;',
        python: 'x = 1',
        go: 'x = 1',
        rust: 'x = 1;',
      },
    },
    {
      id: 'DELPHI-IF',
      sourceLanguage: 'delphi',
      title: 'if then else',
      description: 'Condicional.',
      example: {
        legacy: 'if A then B;',
        java: 'if (a) b();',
        node: 'if (a) b();',
        python: 'if a: b()',
        go: 'if a { b() }',
      },
    },
  ],
  warnings: [
    {
      code: 'COBOL-GOTO',
      sourceLanguage: 'cobol',
      severity: 'warning',
      message: 'GO TO sin equivalente directo',
    },
  ],
};

const summary: MetricsSummary = {
  totals: { jobs: 10, done: 8, failed: 2, cacheHits: 5, linesIn: 100, linesOut: 90, warnings: 4 },
  durationMs: { p50: 3, p95: 12, max: 40 },
  bySource: { cobol: 7, delphi: 3 },
  byTarget: { java: 4, go: 6 },
  byRule: { 'COBOL-IF': 9, 'COBOL-MOVE': 2 },
  byWarning: { 'COBOL-GOTO': 1 },
  perDay: [
    { day: '2026-12-03', total: 4, done: 3, failed: 1 },
    { day: '2026-12-04', total: 6, done: 5, failed: 1 },
  ],
};

const people: User[] = [
  {
    id: 'id-plataforma',
    email: 'pl•••@ej•••.test',
    role: 'admin',
    createdAt: '2026-11-01T10:00:00Z',
    pinned: true,
    self: false,
    tour: null,
  },
  {
    id: 'id-ana',
    email: 'an•••@ej•••.test',
    displayName: 'Ana Pérez',
    role: 'admin',
    createdAt: '2026-11-02T10:00:00Z',
    lastSeenAt: '2026-12-04T10:00:00Z',
    pinned: false,
    self: true,
    activity: { migrations: 14, projects: 2, failed: 1, lastActivityAt: '2026-12-04T10:00:00Z' },
    tour: { status: 'completed', step: 6, version: 1 },
  },
  {
    id: 'id-luis',
    email: 'lu•••@ej•••.test',
    role: 'migrador',
    createdAt: '2026-11-03T10:00:00Z',
    pinned: false,
    self: false,
    activity: { migrations: 3, projects: 0, failed: 0, lastActivityAt: null },
    tour: { status: 'started', step: 2, version: 1 },
  },
];

const tourSummary: TourSummary = {
  key: 'principal',
  version: 1,
  users: 12,
  started: 9,
  completed: 6,
  skipped: 2,
  steps: [
    { step: 0, reached: 9 },
    { step: 1, reached: 8 },
  ],
  activation: [
    { group: 'none', users: 3, withSuccess: 0 },
    { group: 'completed', users: 6, withSuccess: 5 },
    { group: 'skipped', users: 2, withSuccess: 1 },
  ],
};

const ces: SurveySummary = {
  version: 1,
  responses: 12,
  dismissed: 4,
  score: 5.6,
  easy: 0.75,
  distribution: [0, 1, 0, 2, 1, 4, 4],
  pairs: [{ source: 'cobol', target: 'java', responses: 7, score: 5.9 }],
  comments: [{ on: '2026-12-08', score: 3, text: 'Los COPY anidados me costaron.' }],
};

function answer(request: TestRequest): void {
  const url = request.request.url;
  const routes: [RegExp, () => void][] = [
    [/^\/health$/, () => request.flush({ status: 'ok', db: 'ok', cache: 'ok', workers: 2 })],
    [/^\/api\/me$/, () => request.flush({ user: 'laura.mendez@ejemplo.test', role: 'migrador', authenticated: true })],
    [/^\/api\/samples$/, () => request.flush([{ id: 'valida', sourceLanguage: 'cobol', title: 'Valida', code: 'IF X > 0\n  MOVE 1 TO Y\nEND-IF.' }])],
    [/^\/api\/samples\/projects$/, () => request.flush([{ id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa', files: [{ path: 'A.cbl', content: 'x' }] }])],
    [/^\/api\/migrations$/, () => request.flush([job, failedJob])],
    [/^\/api\/migrations\/[^/]+$/, () => request.flush(job)],
    [/^\/api\/projects$/, () => request.flush([project, makeProject({ id: 'P20261205-00000002' }, 'failed')])],
    [/^\/api\/projects\/[^/]+$/, () => request.flush(project)],
    [/^\/api\/rules$/, () => request.flush(catalog)],
    [/^\/api\/metrics\/summary$/, () => request.flush(summary)],
    [/^\/api\/users$/, () => request.flush(people, { headers: { 'X-Total-Count': '23' } })],
    [/^\/api\/journeys\/tour\/[^/]+\/summary$/, () => request.flush(tourSummary)],
    [/^\/api\/surveys\/[^/]+\/summary$/, () => request.flush(ces)],
    [/^\/api\/(journeys|surveys|telemetry)\b/, () => request.flush(null)],
  ];
  const route = routes.find(([pattern]) => pattern.test(url));
  if (!route) throw new Error(`Petición sin respuesta de prueba: ${request.request.method} ${request.request.urlWithParams}`);
  route[1]();
}

async function settle(fixture: ComponentFixture<unknown>): Promise<void> {
  const http = TestBed.inject(HttpTestingController);
  for (let round = 0; round < 8; round++) {
    fixture.detectChanges();
    const pending = http.match(() => true);
    pending.forEach(answer);
    await new Promise((resolve) => setTimeout(resolve));
    if (!pending.length && round > 1) break;
  }
  await fixture.whenStable();
  fixture.detectChanges();
}

function describeViolations(violations: axe.Result[]): string {
  return violations
    .map((violation) => `${violation.impact} ${violation.id}: ${violation.help}\n${violation.nodes.map((node) => `  ${node.target.join(' ')}`).join('\n')}`)
    .join('\n');
}

async function audit(element: HTMLElement): Promise<axe.Result[]> {
  const results = await axe.run(element, {
    resultTypes: ['violations'],
    rules: Object.fromEntries(NEEDS_REAL_RENDERING.map((rule) => [rule, { enabled: false }])),
  });
  return results.violations.filter((violation) => BLOCKING.has(violation.impact ?? ''));
}

interface Scene {
  name: string;
  component: Type<unknown>;
  role?: Role;
  providers?: Provider[];
  inputs?: Record<string, unknown>;
}

const fakePlotly: PlotlyApi = { react: vi.fn(), purge: vi.fn(), Plots: { resize: vi.fn() } };
const cover = signal<HeavyLoad | null>({ label: 'Migrando coop…', detachable: true });

const scenes: Scene[] = [
  { name: 'shell', component: Shell, role: 'admin' },
  { name: 'status-dialog', component: StatusDialog },
  { name: 'landing', component: Landing },
  { name: 'login', component: Login, inputs: { volver: '/historial' } },
  { name: 'privacy', component: Privacy, providers: [{ provide: GOATCOUNTER_SITE, useValue: 'https://legacy2modern.goatcounter.com/count' }] },
  { name: 'migrate', component: Migrate, role: 'migrador' },
  { name: 'migrate-project', component: MigrateProject, role: 'migrador' },
  { name: 'history', component: History, role: 'migrador' },
  { name: 'project-history', component: ProjectHistory, role: 'migrador' },
  { name: 'job-detail', component: JobDetail, role: 'migrador', inputs: { id: job.id } },
  { name: 'project-detail', component: ProjectDetail, role: 'migrador', inputs: { id: project.id } },
  { name: 'rules', component: Rules, role: 'auditor', inputs: { regla: 'COBOL-MOVE' } },
  { name: 'metrics', component: Metrics, role: 'admin', providers: [{ provide: PLOTLY_LOADER, useValue: () => Promise.resolve(fakePlotly) }] },
  { name: 'users', component: Users, role: 'admin' },
  { name: 'tour-popover', component: TourPopover, inputs: { heading: TOUR_STEPS.migrador[2].title, text: TOUR_STEPS.migrador[2].text, position: 2, total: 7, action: 'Usar ejemplo' } },
  { name: 'survey-card', component: SurveyCard, inputs: { stage: 'asking', error: null } },
  { name: 'survey-card with error', component: SurveyCard, inputs: { stage: 'asking', error: 'No pudimos guardar tu respuesta.' } },
  { name: 'loading-screen', component: LoadingScreen, providers: [{ provide: Loading, useValue: { cover, release: () => cover.set(null) } }] },
  { name: 'brand-loader', component: BrandLoader, providers: [{ provide: Loading, useValue: { visible: signal(true) } }] },
];

describe('accessibility (axe)', () => {
  beforeEach(() => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
    vi.stubGlobal('matchMedia', (query: string) => ({ matches: false, media: query, addEventListener: () => {}, removeEventListener: () => {}, addListener: () => {}, removeListener: () => {} }));
    vi.stubGlobal(
      'IntersectionObserver',
      class {
        observe() {}
        unobserve() {}
        disconnect() {}
      },
    );
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('catches an unnamed button and an image without alt text', async () => {
    const element = document.createElement('div');
    element.innerHTML = '<button type="button"><span class="material-symbols-outlined" aria-hidden="true">close</span></button><img src="logo.png">';
    document.body.append(element);
    const violations = await audit(element);
    element.remove();
    expect(violations.map((violation) => violation.id).sort()).toEqual(['button-name', 'image-alt']);
  });

  it.each(scenes)('$name has no serious or critical violations', async ({ component, role, providers = [], inputs = {} }) => {
    TestBed.configureTestingModule({
      providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting(), { provide: MATERIAL_ANIMATIONS, useValue: { animationsDisabled: true } }, ...providers],
    });
    if (role) await signInAs(role, `${role}@ejemplo.test`, 'Ana Pérez');
    const fixture = TestBed.createComponent(component);
    for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value);
    await settle(fixture);
    const violations = await audit(fixture.nativeElement);
    expect(violations, describeViolations(violations)).toEqual([]);
  });

  it('project name dialog has no serious or critical violations', async () => {
    TestBed.configureTestingModule({ providers: [{ provide: MATERIAL_ANIMATIONS, useValue: { animationsDisabled: true } }] });
    const dialog = TestBed.inject(MatDialog);
    openProjectNameDialog(dialog, { name: 'cooperativa.zip', size: 2048 }).subscribe();
    TestBed.tick();
    await new Promise((resolve) => setTimeout(resolve));
    TestBed.tick();
    const violations = await audit(document.querySelector<HTMLElement>('.cdk-overlay-container')!);
    dialog.closeAll();
    expect(violations, describeViolations(violations)).toEqual([]);
  });
});
