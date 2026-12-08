import { MediaMatcher } from '@angular/cdk/layout';
import { FlexibleConnectedPositionStrategy } from '@angular/cdk/overlay';
import { Location } from '@angular/common';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { Component, signal } from '@angular/core';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { MatDialog, type MatDialogRef } from '@angular/material/dialog';
import { Router, RouterOutlet, provideRouter } from '@angular/router';
import type { JourneyEvent, Role } from './models';
import { Analytics } from './analytics';
import { Auth } from './auth';
import { RunState } from './run-state';
import { signInAs } from './testing';
import { SCREEN_TOURS, TOUR_COMPACT_QUERY, TOUR_DELAY_MS, TOUR_DOCK_QUERY, TOUR_FLUSH_MS, TOUR_HOLE_PADDING, TOUR_STEPS, TOUR_TARGET_CLASS, TOUR_VEIL_CLASS, Tour, storedTourVersion, tourStorageKey } from './tour';

@Component({
  template: `
    <form data-tour="origen"><input aria-label="Nombre" /></form>
    <button type="button" data-tour="ejemplos">Ejemplos</button>
    <button type="button" data-tour="migrar">Migrar</button>
    <nav data-tour="modo">Archivo · Proyecto</nav>
  `,
})
class MigratePage {}

@Component({
  template: `
    <nav data-tour="tipo">Archivos · Proyectos</nav>
    <div data-tour="estado">Todas · Terminadas</div>
    <a data-tour="fila">1</a>
  `,
})
class HistoryPage {}

@Component({ template: `<p>Reglas</p>` })
class RulesPage {}

@Component({
  template: `
    <label data-tour="buscar">Buscar</label>
    <section data-tour="usuarios">Usuarios</section>
  `,
})
class UsersPage {}

@Component({
  imports: [RouterOutlet],
  template: `
    <aside class="side">
      <nav aria-label="Principal">
        <a data-tour="historial">Historial</a>
        <a data-tour="reglas">Reglas</a>
        <a data-tour="metricas">Métricas</a>
      </nav>
      <button type="button" class="help" data-tour="ayuda">Ayuda</button>
    </aside>
    <router-outlet />
  `,
})
class Frame {}

describe('Tour', () => {
  let tour: Tour;
  let http: HttpTestingController;
  let router: Router;
  let fixture: ComponentFixture<Frame>;

  async function setup(role: Role | null = 'migrador', journeys?: { tour: { key: string; version: number; status: 'completed' | 'skipped' | 'started'; step: number } | null }) {
    TestBed.configureTestingModule({
      providers: [
        provideRouter([
          { path: 'migrar', component: MigratePage },
          { path: 'historial', component: HistoryPage },
          { path: 'reglas', component: RulesPage },
          { path: 'admin/usuarios', component: UsersPage },
          { path: 'viejo', redirectTo: 'migrar' },
          { path: '', pathMatch: 'full', component: RulesPage },
        ]),
        provideHttpClient(),
        provideHttpClientTesting(),
      ],
    });
    http = TestBed.inject(HttpTestingController);
    if (role) await signInAs(role, `${role}@ejemplo.test`, undefined, journeys ? { journeys } : {});
    tour = TestBed.inject(Tour);
    router = TestBed.inject(Router);
    fixture = TestBed.createComponent(Frame);
    await router.navigateByUrl(role === 'auditor' || !role ? '/historial' : '/migrar');
    await fixture.whenStable();
  }

  const popover = () => document.querySelector<HTMLElement>('mg-tour-popover');
  const button = (label: string) => [...(popover()?.querySelectorAll<HTMLButtonElement>('button') ?? [])].find((item) => item.textContent?.trim() === label);
  const veil = () => document.querySelector<HTMLElement>(`.${TOUR_VEIL_CLASS}`);
  const hole = () => ['top', 'right', 'bottom', 'left'].map((edge) => veil()?.style.getPropertyValue(`--mg-tour-${edge}`) ?? '');
  const anchor = (name: string) => document.querySelector<HTMLElement>(`[data-tour="${name}"]`);
  const sent = (): JourneyEvent[] =>
    http.match('/api/journeys/tour/principal/events').flatMap((request) => {
      request.flush(null, { status: 204, statusText: 'No Content' });
      return (request.request.body as { events: JourneyEvent[] }).events;
    });

  const storageKey = (role: Role) => tourStorageKey(`${role}@ejemplo.test`);
  const stored = (role: Role = 'migrador') => localStorage.getItem(storageKey(role));

  beforeEach(() => localStorage.clear());
  afterEach(() => {
    localStorage.clear();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('declares short steps per role, ending at the help button', () => {
    expect(TOUR_STEPS.migrador.map((step) => step.anchor ?? null)).toEqual([null, 'modo', 'ejemplos', 'origen', 'migrar', 'historial', 'ayuda']);
    expect(TOUR_STEPS.migrador[2].action).toBe('sample');
    expect(TOUR_STEPS.migrador[4].text).toContain('Ctrl/⌘ + Enter');
    expect(TOUR_STEPS.admin).toBe(TOUR_STEPS.migrador);
    expect(TOUR_STEPS.auditor.map((step) => step.anchor ?? null)).toEqual([null, 'historial', 'reglas', 'metricas', 'ayuda']);
    for (const step of [...TOUR_STEPS.migrador, ...TOUR_STEPS.auditor]) expect(step.text.length).toBeLessThanOrEqual(90);
  });

  it('keeps one key per user without the email', () => {
    expect(tourStorageKey('ana@ejemplo.test')).toMatch(/^mg\.tour\.principal\.[0-9a-z]+$/);
    expect(tourStorageKey('ana@ejemplo.test')).not.toContain('ana');
    expect(tourStorageKey('ana@ejemplo.test')).not.toBe(tourStorageKey('luis@ejemplo.test'));
    expect(storedTourVersion('ana@ejemplo.test')).toBe(0);
    localStorage.setItem(tourStorageKey('ana@ejemplo.test'), '2:completed');
    expect(storedTourVersion('ana@ejemplo.test')).toBe(2);
    expect(storedTourVersion('luis@ejemplo.test')).toBe(0);
    localStorage.setItem(tourStorageKey('ana@ejemplo.test'), 'basura');
    expect(storedTourVersion('ana@ejemplo.test')).toBe(0);
  });

  describe('starts on its own only when', () => {
    it('the user has never seen it or saw an older version', async () => {
      await setup('migrador', { tour: null });
      expect(tour.canAutoStart()).toBe(true);
    });

    it('treats an older version as unseen', async () => {
      await setup('migrador', { tour: { key: 'principal', version: 0, status: 'completed', step: 6 } });
      expect(tour.canAutoStart()).toBe(true);
    });

    it('not when the account already has it', async () => {
      await setup('migrador', { tour: { key: 'principal', version: 1, status: 'started', step: 2 } });
      expect(tour.seen()).toBe(true);
      expect(tour.canAutoStart()).toBe(false);
    });

    it('not when this browser remembers it', async () => {
      localStorage.setItem(storageKey('migrador'), '1:skipped');
      await setup();
      expect(tour.canAutoStart()).toBe(false);
    });

    it('not without a session', async () => {
      await setup(null);
      expect(tour.seen()).toBe(false);
      expect(tour.canAutoStart()).toBe(false);
    });

    it('not during a migration', async () => {
      await setup();
      const busy = signal(true);
      const detach = TestBed.inject(RunState).attach(busy);
      expect(tour.canAutoStart()).toBe(false);
      busy.set(false);
      expect(tour.canAutoStart()).toBe(true);
      detach();
    });

    it('not with a dialog open', async () => {
      await setup();
      vi.spyOn(TestBed.inject(MatDialog), 'openDialogs', 'get').mockReturnValue([{} as MatDialogRef<unknown>]);
      expect(tour.canAutoStart()).toBe(false);
    });

    it('only on the home screen of the role', async () => {
      await setup();
      await router.navigateByUrl('/historial');
      expect(tour.canAutoStart()).toBe(false);
      await router.navigateByUrl('/migrar');
      expect(tour.canAutoStart()).toBe(true);
    });

    it('not on small screens', async () => {
      await setup();
      vi.spyOn(TestBed.inject(MediaMatcher), 'matchMedia').mockImplementation((query) => ({ matches: query === TOUR_COMPACT_QUERY }) as MediaQueryList);
      expect(tour.canAutoStart()).toBe(false);
    });
  });

  it('waits for the page to settle before opening, and stops when disarmed', async () => {
    await setup();
    const disarm = tour.arm();
    expect(tour.active()).toBe(false);
    await new Promise((resolve) => setTimeout(resolve, TOUR_DELAY_MS / 2));
    expect(tour.active()).toBe(false);
    await vi.waitFor(() => expect(tour.active()).toBe(true), { timeout: 3000, interval: 20 });
    expect(tour.mode()).toBe('first');
    expect(popover()?.textContent).toContain('Paso 1 de 7');
    disarm();
    expect(tour.active()).toBe(false);
    expect(popover()).toBeNull();
    expect(sent()).toEqual([{ step: 0, action: 'started' }]);
  });

  it('does not open on its own after it was seen', async () => {
    await setup('migrador', { tour: { key: 'principal', version: 1, status: 'completed', step: 6 } });
    const disarm = tour.arm();
    await router.navigateByUrl('/migrar');
    await new Promise((resolve) => setTimeout(resolve, TOUR_DELAY_MS + 100));
    expect(tour.active()).toBe(false);
    disarm();
  });

  it('walks every step, navigating and highlighting, and reports the run in one batch', async () => {
    await setup();
    await tour.start('first');
    expect(TestBed.inject(Auth).profile()?.journeys?.tour).toEqual({ key: 'principal', version: 1, status: 'started', step: 0 });
    expect(tour.seen()).toBe(true);
    const dialog = popover()?.querySelector('[role="dialog"]');
    expect(dialog?.getAttribute('aria-modal')).toBe('true');
    expect(document.getElementById(dialog?.getAttribute('aria-labelledby') ?? '')?.textContent).toBe('Te damos la bienvenida');
    expect(button('Atrás')).toBeUndefined();
    expect(document.activeElement?.textContent?.trim()).toBe('Siguiente');

    await tour.next();
    expect(router.url).toBe('/migrar');
    expect(anchor('modo')?.classList).toContain(TOUR_TARGET_CLASS);
    expect(popover()?.textContent).toContain('Paso 2 de 7');
    expect(popover()?.textContent).toContain('Archivo o proyecto');
    expect(button('Cargar un ejemplo')).toBeUndefined();

    await tour.back();
    expect(anchor('modo')?.classList).not.toContain(TOUR_TARGET_CLASS);
    expect(tour.index()).toBe(0);

    for (let step = 1; step < 7; step++) await tour.next();
    expect(anchor('ayuda')?.classList).toContain(TOUR_TARGET_CLASS);
    expect(button('Listo')).toBeDefined();
    http.expectNone('/api/journeys/tour/principal/events');

    await tour.next();
    expect(tour.active()).toBe(false);
    expect(popover()).toBeNull();
    expect(anchor('ayuda')?.classList).not.toContain(TOUR_TARGET_CLASS);
    expect(TestBed.inject(Auth).profile()?.journeys?.tour).toEqual({ key: 'principal', version: 1, status: 'completed', step: 6 });
    const batch = http.expectOne('/api/journeys/tour/principal/events');
    expect(batch.request.method).toBe('POST');
    expect(batch.request.body).toEqual({
      version: 1,
      events: [
        { step: 0, action: 'started' },
        ...[1, 2, 3, 4, 5, 6].map((step) => ({ step, action: 'step' })),
        { step: 6, action: 'completed' },
      ],
    });
    batch.flush(null, { status: 204, statusText: 'No Content' });
    expect(stored()).toBeNull();
  });

  it('remembers the state in this browser only while the API has not confirmed it', async () => {
    await setup();
    await tour.start('first');
    tour.skip();
    http.expectOne('/api/journeys/tour/principal/events').flush(null, { status: 503, statusText: 'Unavailable' });
    expect(stored()).toBe('1:skipped');
    expect(stored('auditor')).toBeNull();
    tour.replay();
    await vi.waitFor(() => expect(tour.mode()).toBe('replay'));
    tour.skip();
    http.expectOne('/api/journeys/tour/principal/events').flush(null, { status: 204, statusText: 'No Content' });
    expect(stored()).toBe('1:skipped');
  });

  it('forgets the saved state once the API confirms a later run', async () => {
    localStorage.setItem(storageKey('migrador'), '1:started');
    await setup('migrador', { tour: null });
    await tour.start('first');
    tour.skip();
    http.expectOne('/api/journeys/tour/principal/events').flush(null, { status: 204, statusText: 'No Content' });
    expect(stored()).toBeNull();
  });

  it('keeps only the state and asks not to measure when the user opted out', async () => {
    await setup();
    TestBed.inject(Analytics).setOptOut(true);
    await tour.start('first');
    await tour.next();
    await tour.next();
    tour.skip();
    const request = http.expectOne('/api/journeys/tour/principal/events');
    expect(request.request.body).toEqual({
      version: 1,
      events: [
        { step: 0, action: 'started' },
        { step: 2, action: 'skipped' },
      ],
      measure: false,
    });
    request.flush(null, { status: 204, statusText: 'No Content' });
    TestBed.inject(Analytics).setOptOut(false);
  });

  it('hides the sample action when there are no samples', async () => {
    await setup();
    const detach = TestBed.inject(RunState).attach(signal(false), () => false, signal(false));
    await tour.start('first');
    await tour.next();
    await tour.next();
    expect(anchor('ejemplos')?.classList).toContain(TOUR_TARGET_CLASS);
    expect(button('Cargar un ejemplo')).toBeUndefined();
    detach();
    tour.skip();
  });

  it('loads a sample from the Ejemplos step and moves on', async () => {
    await setup();
    const loadSample = vi.fn(() => true);
    const detach = TestBed.inject(RunState).attach(signal(false), loadSample);
    await tour.start('first');
    await tour.next();
    await tour.next();
    expect(anchor('ejemplos')?.classList).toContain(TOUR_TARGET_CLASS);
    button('Cargar un ejemplo')?.click();
    await vi.waitFor(() => expect(tour.index()).toBe(3));
    expect(loadSample).toHaveBeenCalledOnce();
    expect(anchor('origen')?.classList).toContain(TOUR_TARGET_CLASS);
    await tour.act();
    expect(loadSample).toHaveBeenCalledOnce();
    expect(tour.index()).toBe(4);
    detach();
    tour.skip();
  });

  it('names the icon when the menu only shows icons', async () => {
    await setup('auditor');
    fixture.nativeElement.querySelector('aside').classList.add('collapsed');
    await tour.start('first');
    await tour.next();
    expect(popover()?.textContent).toContain('El icono de Historial');
    fixture.nativeElement.querySelector('aside').classList.remove('collapsed');
    await tour.back();
    await tour.next();
    expect(popover()?.textContent).toContain('Aquí quedan las migraciones');
    tour.skip();
  });

  it('opens above the bottom bar on phones and keeps the full text, since the bar shows labels', async () => {
    await setup('auditor');
    vi.spyOn(TestBed.inject(MediaMatcher), 'matchMedia').mockImplementation((query) => ({ matches: query === TOUR_COMPACT_QUERY || query === TOUR_DOCK_QUERY }) as MediaQueryList);
    const positions = vi.spyOn(FlexibleConnectedPositionStrategy.prototype, 'withPositions');
    const preferred = () => positions.mock.lastCall![0][0];
    await tour.start('first');
    await tour.next();
    expect(popover()?.textContent).toContain('Aquí quedan las migraciones');
    expect(preferred()).toMatchObject({ originY: 'top', overlayY: 'bottom' });
    await tour.next();
    await tour.next();
    await tour.next();
    expect(anchor('ayuda')?.classList).toContain(TOUR_TARGET_CLASS);
    expect(preferred()).toMatchObject({ originX: 'end', overlayX: 'start' });
    tour.skip();
  });

  it('sends what is pending with a beacon when the page is left', async () => {
    await setup('auditor');
    const sendBeacon = vi.fn((_url: string, _body: Blob) => true);
    vi.stubGlobal('navigator', Object.assign(Object.create(navigator), { sendBeacon }));
    const disarm = tour.arm();
    await tour.start('first');
    dispatchEvent(new Event('pagehide'));
    expect(sendBeacon).toHaveBeenCalledOnce();
    expect(sendBeacon.mock.calls[0][0]).toBe('/api/journeys/tour/principal/events');
    expect(tour.pending).toEqual([]);
    dispatchEvent(new Event('pagehide'));
    expect(sendBeacon).toHaveBeenCalledOnce();
    disarm();
  });

  it('follows the popover buttons', async () => {
    await setup('auditor');
    await tour.start('first');
    expect(popover()?.textContent).toContain('Paso 1 de 5');
    button('Siguiente')?.click();
    await vi.waitFor(() => expect(tour.index()).toBe(1));
    expect(anchor('historial')?.classList).toContain(TOUR_TARGET_CLASS);
    button('Atrás')?.click();
    await vi.waitFor(() => expect(tour.index()).toBe(0));
    button('Saltar')?.click();
    expect(tour.active()).toBe(false);
    expect(sent()).toEqual([
      { step: 0, action: 'started' },
      { step: 1, action: 'step' },
      { step: 0, action: 'skipped' },
    ]);
  });

  it('skips with Escape and gives the focus back', async () => {
    await setup('auditor');
    const help = anchor('ayuda')!;
    help.focus();
    await tour.start('first');
    await tour.next();
    expect(document.activeElement).not.toBe(help);
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    expect(tour.active()).toBe(true);
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(tour.active()).toBe(false);
    expect(document.activeElement).toBe(help);
    expect(TestBed.inject(Auth).profile()?.journeys?.tour?.status).toBe('skipped');
    expect(sent().at(-1)).toEqual({ step: 1, action: 'skipped' });
  });

  it('does not interrupt someone typing, and takes the focus when opened by hand', async () => {
    await setup();
    const field = document.querySelector<HTMLInputElement>('form input')!;
    field.focus();
    expect(tour.canAutoStart()).toBe(false);
    field.blur();
    expect(tour.canAutoStart()).toBe(true);
    field.focus();
    await tour.start('first');
    expect(popover()?.contains(document.activeElement)).toBe(true);
    tour.skip();
    expect(document.activeElement).toBe(field);
  });

  describe('veil', () => {
    const rect = (left: number, top: number, width: number, height: number) => new DOMRect(left, top, width, height);
    const pad = TOUR_HOLE_PADDING;

    it('blurs the whole page on the welcome step, behind a modal popover that keeps the focus', async () => {
      await setup();
      await tour.start('first');
      expect(veil()).not.toBeNull();
      expect(hole()).toEqual(['', '', '', '']);
      expect(popover()?.querySelector('[role="dialog"]')?.getAttribute('aria-modal')).toBe('true');
      expect(popover()?.querySelectorAll('.cdk-focus-trap-anchor')).toHaveLength(2);
      tour.skip();
    });

    it('leaves a sharp hole around the anchor that follows it on scroll and resize', async () => {
      await setup();
      await tour.start('first');
      const box = vi.spyOn(anchor('modo')!, 'getBoundingClientRect').mockReturnValue(rect(100, 40, 200, 30));
      await tour.next();
      expect(hole()).toEqual([`${40 - pad}px`, `${300 + pad}px`, `${70 + pad}px`, `${100 - pad}px`]);
      box.mockReturnValue(rect(100, 10, 200, 30));
      document.body.dispatchEvent(new Event('scroll'));
      await vi.waitFor(() => expect(hole()[0]).toBe(`${10 - pad}px`));
      box.mockReturnValue(rect(60, 10, 200, 30));
      dispatchEvent(new Event('resize'));
      await vi.waitFor(() => expect(hole()[3]).toBe(`${60 - pad}px`));
      await tour.back();
      expect(hole()).toEqual(['', '', '', '']);
      tour.skip();
    });

    it('ignores clicks and goes away with the tour', async () => {
      await setup();
      await tour.start('first');
      veil()?.click();
      expect(tour.active()).toBe(true);
      tour.skip();
      expect(veil()).toBeNull();
    });
  });

  it('replays from the help button without touching the saved state', async () => {
    await setup('auditor', { tour: { key: 'principal', version: 1, status: 'skipped', step: 2 } });
    tour.replay();
    await vi.waitFor(() => expect(tour.active()).toBe(true));
    expect(tour.mode()).toBe('replay');
    tour.replay();
    expect(document.activeElement?.textContent?.trim()).toBe('Siguiente');
    for (let step = 0; step < 5; step++) await tour.next();
    expect(tour.active()).toBe(false);
    expect(TestBed.inject(Auth).profile()?.journeys?.tour?.status).toBe('skipped');
    expect(sent()).toEqual([{ step: 0, action: 'replayed' }, ...[1, 2, 3, 4].map((step) => ({ step, action: 'step' }))]);
  });

  it('runs as a first time from the help button when it was never seen', async () => {
    await setup('auditor');
    tour.replay();
    await vi.waitFor(() => expect(tour.active()).toBe(true));
    expect(tour.mode()).toBe('first');
    tour.skip();
    expect(sent()).toEqual([
      { step: 0, action: 'started' },
      { step: 0, action: 'skipped' },
    ]);
  });

  describe('closes as skipped when the user navigates', () => {
    it('from the welcome step, without coming back to Migrar', async () => {
      await setup();
      const disarm = tour.arm();
      await tour.start('first');
      await router.navigateByUrl('/historial');
      expect(tour.active()).toBe(false);
      expect(router.url).toBe('/historial');
      expect(sent().at(-1)).toEqual({ step: 0, action: 'skipped' });
      expect(TestBed.inject(Auth).profile()?.journeys?.tour?.status).toBe('skipped');
      disarm();
    });

    it('from a step with an anchor, even when the anchor survives', async () => {
      await setup('auditor');
      const disarm = tour.arm();
      await tour.start('first');
      await tour.next();
      await router.navigateByUrl('/migrar');
      expect(tour.active()).toBe(false);
      expect(anchor('historial')?.classList).not.toContain(TOUR_TARGET_CLASS);
      expect(sent().at(-1)).toEqual({ step: 1, action: 'skipped' });
      disarm();
    });

    it('with the browser Back button', async () => {
      await setup();
      router.setUpLocationChangeListener();
      await router.navigateByUrl('/historial');
      await router.navigateByUrl('/migrar');
      const disarm = tour.arm();
      await tour.start('first');
      await tour.next();
      TestBed.inject(Location).back();
      await vi.waitFor(() => expect(tour.active()).toBe(false));
      await vi.waitFor(() => expect(router.url).toBe('/historial'));
      expect(sent().at(-1)).toEqual({ step: 1, action: 'skipped' });
      disarm();
    });

    it('but not on its own navigations, redirects included', async () => {
      await setup('migrador', { tour: { key: 'principal', version: 1, status: 'completed', step: 6 } });
      const disarm = tour.arm();
      await router.navigateByUrl('/historial');
      tour.replay();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      await tour.next();
      expect(router.url).toBe('/migrar');
      expect(tour.active()).toBe(true);
      expect(anchor('modo')?.classList).toContain(TOUR_TARGET_CLASS);
      for (let step = 2; step < 6; step++) await tour.next();
      expect(tour.index()).toBe(5);
      await tour.back();
      await tour.next();
      expect(tour.active()).toBe(true);
      await router.navigateByUrl('/viejo');
      expect(tour.active()).toBe(false);
      disarm();
    });
  });

  it('sends pending events every few seconds and never retries a failed batch', async () => {
    await setup('auditor');
    vi.useFakeTimers();
    await tour.start('first');
    await tour.next();
    http.expectNone('/api/journeys/tour/principal/events');
    vi.advanceTimersByTime(TOUR_FLUSH_MS);
    const batch = http.expectOne('/api/journeys/tour/principal/events');
    expect(batch.request.body.events).toEqual([
      { step: 0, action: 'started' },
      { step: 1, action: 'step' },
    ]);
    batch.flush(null, { status: 500, statusText: 'Server Error' });
    vi.advanceTimersByTime(TOUR_FLUSH_MS * 3);
    http.expectNone('/api/journeys/tour/principal/events');
    expect(tour.pending).toEqual([]);
    tour.flush();
    http.expectNone('/api/journeys/tour/principal/events');
    tour.skip();
  });

  describe('help for the current screen', () => {
    const events = () => vi.spyOn(TestBed.inject(Analytics), 'event');

    it('declares 2 to 4 short steps per screen, anchored to the page', () => {
      for (const steps of Object.values(SCREEN_TOURS)) {
        expect(steps.length).toBeGreaterThanOrEqual(2);
        expect(steps.length).toBeLessThanOrEqual(4);
        for (const step of steps) {
          expect(step.anchor).toBeDefined();
          expect(step.route).toBeUndefined();
          expect(step.text.length).toBeLessThanOrEqual(90);
        }
      }
      expect(Object.keys(SCREEN_TOURS)).not.toContain('migrar');
    });

    it('walks only the anchors on the page, counts them and never reaches the API', async () => {
      await setup('migrador', { tour: null });
      const count = events();
      const disarm = tour.arm();
      await router.navigateByUrl('/historial');
      tour.help();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      expect(tour.mode()).toBe('screen');
      expect(count).toHaveBeenCalledWith('ayuda/historial');
      expect(tour.steps().map((step) => step.anchor)).toEqual(['tipo', 'estado', 'fila']);
      expect(popover()?.textContent).toContain('Paso 1 de 3');
      expect(anchor('tipo')?.classList).toContain(TOUR_TARGET_CLASS);
      tour.help();
      expect(document.activeElement?.textContent?.trim()).toBe('Siguiente');
      await tour.next();
      await tour.next();
      expect(popover()?.textContent).toContain('Paso 3 de 3');
      expect(router.url).toBe('/historial');
      await tour.next();
      expect(tour.active()).toBe(false);
      expect(TestBed.inject(Auth).profile()?.journeys?.tour).toBeNull();
      expect(tour.pending).toEqual([]);
      tour.flush();
      http.expectNone('/api/journeys/tour/principal/events');
      disarm();
    });

    it('skips without touching the saved state, and closes when leaving the screen', async () => {
      await setup('auditor', { tour: null });
      const disarm = tour.arm();
      tour.help();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      tour.skip();
      expect(tour.active()).toBe(false);
      tour.help();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      await router.navigateByUrl('/reglas');
      expect(tour.active()).toBe(false);
      expect(TestBed.inject(Auth).profile()?.journeys?.tour).toBeNull();
      expect(stored('auditor')).toBeNull();
      http.expectNone('/api/journeys/tour/principal/events');
      disarm();
    });

    it('opens the main tour on Migrar', async () => {
      await setup('migrador', { tour: { key: 'principal', version: 1, status: 'completed', step: 6 } });
      const count = events();
      tour.help();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      expect(tour.mode()).toBe('replay');
      expect(count).toHaveBeenCalledWith('ayuda/migrar');
      expect(popover()?.textContent).toContain('Paso 1 de 7');
      tour.skip();
      expect(sent()).toEqual([{ step: 0, action: 'replayed' }]);
    });

    it('falls back to the main tour when no anchor of the screen is on the page', async () => {
      await setup('auditor', { tour: { key: 'principal', version: 1, status: 'completed', step: 4 } });
      await router.navigateByUrl('/reglas');
      expect(tour.screenSteps('reglas')).toEqual([]);
      tour.help();
      await vi.waitFor(() => expect(tour.mode()).toBe('replay'));
      tour.skip();
      sent();
    });

    it('shows Usuarios steps only to admins', async () => {
      await setup('admin');
      await router.navigateByUrl('/admin/usuarios');
      expect(tour.screenSteps('usuarios').map((step) => step.anchor)).toEqual(['buscar', 'usuarios']);
      TestBed.resetTestingModule();
      await setup('migrador');
      await router.navigateByUrl('/admin/usuarios');
      expect(tour.screenSteps('usuarios')).toEqual([]);
    });

    it('does not count screens outside the list', async () => {
      await setup('auditor', { tour: { key: 'principal', version: 1, status: 'completed', step: 4 } });
      const count = events();
      await router.navigateByUrl('/');
      tour.help();
      await vi.waitFor(() => expect(tour.active()).toBe(true));
      expect(count).not.toHaveBeenCalled();
      tour.skip();
      sent();
    });
  });
});
