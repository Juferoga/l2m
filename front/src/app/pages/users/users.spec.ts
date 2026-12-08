import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import type { SurveySummary, TourSummary, User } from '../../core/models';
import { signInAs } from '../../core/testing';
import { SEARCH_DEBOUNCE_MS, Users, activityLabel, failedLabel, formatDay, formatScore, tourLabel } from './users';

describe('Users', () => {
  const people: User[] = [
    { id: 'id-plataforma', email: 'pl•••@ej•••.test', role: 'admin', createdAt: '2026-11-01T10:00:00Z', pinned: true, self: false, tour: null },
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
  const summary: TourSummary = {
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
  const total = (count: number) => ({ headers: { 'X-Total-Count': String(count) } });
  let http: HttpTestingController;

  async function setup(revealEmails = false, survey: SurveySummary | null = null) {
    TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    await signInAs('admin', 'ana@ejemplo.test', 'Ana Pérez', { revealEmails });
    const fixture = TestBed.createComponent(Users);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=0').flush(people, total(23));
    http.expectOne('/api/journeys/tour/principal/summary').flush(summary);
    const cesRequest = http.expectOne('/api/surveys/ces/summary');
    if (survey) cesRequest.flush(survey);
    else cesRequest.flush(null, { status: 404, statusText: 'Not Found' });
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    const select = (index: number) => element.querySelectorAll<HTMLSelectElement>('select.role')[index];
    const rows = () => element.querySelectorAll('tr.row');
    return { fixture, element, select, rows };
  }

  async function settle(fixture: Awaited<ReturnType<typeof setup>>['fixture']) {
    await fixture.whenStable();
    fixture.detectChanges();
  }

  it('lists users with their role, marks, activity, tour and the total', async () => {
    const { element, select, rows } = await setup();
    expect(rows().length).toBe(3);
    expect(element.querySelector('.board-head #users-title')?.textContent).toContain('23 usuarios');
    expect(rows()[0].textContent).toContain('fijo');
    expect(rows()[0].textContent).toContain('pl•••@ej•••.test');
    expect(select(0).disabled).toBe(true);
    expect(rows()[1].textContent).toContain('Ana Pérez');
    expect(rows()[1].textContent).toContain('tú');
    expect(rows()[1].textContent).toContain('an•••@ej•••.test');
    expect(rows()[1].querySelector('.activity')?.textContent).toContain('14 · 2 proy.');
    expect(rows()[1].querySelector('.failed')?.textContent?.trim()).toBe('1 fallo');
    expect(rows()[1].querySelector('.journey')?.textContent?.trim()).toBe('Completado');
    expect(rows()[2].querySelector('.journey')?.textContent?.trim()).toBe('En curso · paso 3');
    expect(rows()[2].querySelector('.failed')).toBeNull();
    expect(rows()[0].querySelector('.journey')?.textContent?.trim()).toBe('—');
    expect(select(1).value).toBe('admin');
    expect([...select(2).options].map((option) => option.textContent?.trim())).toEqual(['Administrador', 'Migrador', 'Auditor (solo lectura)']);
    expect(select(2).value).toBe('migrador');
    expect(element.querySelector('.reveal')).toBeNull();
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.placeholder).toBe('Buscar por nombre');
  });

  it('summarizes the tour funnel and the activation by group, always with n', async () => {
    const { element } = await setup();
    const tour = element.querySelector('.tour');
    expect(tour?.querySelector('#tour-title')?.textContent).toContain('versión 1 · 12 usuarios');
    const tiles = [...(tour?.querySelectorAll('.tile') ?? [])].map((tile) => `${tile.querySelector('.label')?.textContent} ${tile.querySelector('strong')?.textContent}`);
    expect(tiles).toEqual(['Completaron 6', 'Saltaron 2', 'En curso 1', 'Sin empezar 3']);
    const detail = tour?.querySelector<HTMLDetailsElement>('details.tour-more');
    expect(detail?.open).toBe(false);
    expect(detail?.querySelector('summary')?.textContent).toContain('Detalle');
    expect(detail?.querySelectorAll('.tour-block').length).toBe(2);
    const bars = [...(tour?.querySelectorAll('.bars li') ?? [])].map((bar) => [...bar.children].map((part) => part.textContent?.trim()).filter(Boolean).join(' '));
    expect(bars).toEqual(['Completaron 5 de 6 · 83%', 'Saltaron 1 de 2 · 50%', 'En curso 0 de 0 · —', 'Sin empezar 0 de 3 · 0%', 'Paso 1 9 de 9', 'Paso 2 8 de 9']);
    const table = tour?.querySelector('.sr-only > table');
    expect(table?.getAttribute('aria-labelledby')).toBe('activation-title');
    expect([...(table?.querySelectorAll('tbody tr')[0]?.children ?? [])].map((cell) => cell.textContent)).toEqual(['Completaron', '6', '5', '83%']);
  });

  it('summarizes the CES survey in its own collapsed detail', async () => {
    const { element } = await setup(false, ces);
    const detail = element.querySelector<HTMLDetailsElement>('details.ces');
    expect(detail?.open).toBe(false);
    expect(detail?.querySelector('summary')?.textContent).toContain('Encuesta CES · versión 1 · 12 respuestas');
    const tiles = [...(detail?.querySelectorAll('.tile') ?? [])].map((tile) => `${tile.querySelector('.label')?.textContent} ${tile.querySelector('strong')?.textContent}`);
    expect(tiles).toEqual([`Puntaje medio ${formatScore(5.6)} / 7`, 'Fácil (5 a 7) 75%', 'Respuestas 12', 'Ahora no 4']);
    const bars = [...(detail?.querySelectorAll('.bars li') ?? [])].map((bar) => [...bar.children].map((part) => part.textContent?.trim()).filter(Boolean).join(' '));
    expect(bars.slice(0, 7)).toEqual(['1 · Muy difícil 0', '2 1', '3 0', '4 2', '5 1', '6 4', '7 · Muy fácil 4']);
    expect(bars[7]).toBe(`COBOL → Java ${formatScore(5.9)} · 7 resp.`);
    const comment = detail?.querySelector('.ces-comments li');
    expect(comment?.textContent).toContain('Los COPY anidados me costaron.');
    expect(comment?.textContent).toContain(`${formatDay('2026-12-08')} · 3 / 7`);
    expect(detail?.textContent).not.toContain('@');
  });

  it('holds back CES figures under five answers and says how many there are', async () => {
    const { element } = await setup(false, { version: 1, responses: 3, dismissed: 2, score: null, easy: null, distribution: null, pairs: [], comments: [] });
    const detail = element.querySelector('details.ces');
    expect(detail?.querySelector('summary')?.textContent).toContain('3 respuestas');
    expect(detail?.querySelector('.ces-note')?.textContent).toContain('Aún no hay suficientes respuestas (3 de 5)');
    expect(detail?.querySelector('.tile')).toBeNull();
    expect(detail?.querySelector('.bars')).toBeNull();
  });

  it('says no pair has enough answers yet and skips the comment list', async () => {
    const { element } = await setup(false, { ...ces, pairs: null, comments: null });
    expect(element.querySelector('details.ces .ces-note')?.textContent).toContain('Ningún par llega aún a 5 respuestas');
    expect(element.querySelector('.ces-comments')).toBeNull();
    expect(formatDay('no-es-fecha')).toBe('no-es-fecha');
  });

  it('hides the summary when the API does not offer it', async () => {
    TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    await signInAs('admin');
    const fixture = TestBed.createComponent(Users);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=0').flush(people, total(3));
    http.expectOne('/api/journeys/tour/principal/summary').flush(null, { status: 404, statusText: 'Not Found' });
    http.expectOne('/api/surveys/ces/summary').flush(null, { status: 404, statusText: 'Not Found' });
    await settle(fixture);
    expect(fixture.nativeElement.querySelector('.tour')).toBeNull();
    expect(fixture.nativeElement.querySelector('details.ces')).toBeNull();
    expect(fixture.nativeElement.querySelectorAll('tr.row').length).toBe(3);
  });

  it('debounces the search and starts again from the first page', async () => {
    const { fixture } = await setup();
    fixture.componentInstance.pageIndex.set(1);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=20').flush([], total(23));
    await settle(fixture);

    fixture.componentInstance.query.set('an');
    fixture.componentInstance.query.set('ana ');
    fixture.detectChanges();
    http.expectNone((request) => request.url === '/api/users');
    await new Promise((resolve) => setTimeout(resolve, SEARCH_DEBOUNCE_MS));
    const search = await vi.waitFor(
      () => {
        fixture.detectChanges();
        return http.expectOne('/api/users?limit=20&offset=0&q=ana');
      },
      { timeout: 3000, interval: 20 },
    );
    search.flush([people[1]], total(1));
    await settle(fixture);
    expect(fixture.nativeElement.querySelectorAll('tr.row').length).toBe(1);
  });

  it('changes a role optimistically by id', async () => {
    const { fixture, select } = await setup();
    fixture.componentInstance.changeRole(people[2], 'auditor');
    fixture.detectChanges();
    expect(select(2).value).toBe('auditor');
    expect(select(2).disabled).toBe(true);
    const request = http.expectOne('/api/users/id-luis/role');
    expect(request.request.method).toBe('PUT');
    expect(request.request.body).toEqual({ role: 'auditor' });
    request.flush({ ...people[2], role: 'auditor' });
    await settle(fixture);
    expect(select(2).value).toBe('auditor');
    expect(select(2).disabled).toBe(false);
  });

  it('ignores the pinned admin and an unchanged role', async () => {
    const { fixture } = await setup();
    fixture.componentInstance.changeRole(people[0], 'migrador');
    fixture.componentInstance.changeRole(people[2], 'migrador');
    http.expectNone((request) => request.url.includes('/role'));
  });

  it('refreshes the session after changing its own role', async () => {
    const { fixture } = await setup();
    fixture.componentInstance.changeRole(people[1], 'migrador');
    http.expectOne('/api/users/id-ana/role').flush({ ...people[1], role: 'migrador' });
    await settle(fixture);
    http.expectOne('/api/me').flush({ user: 'ana@ejemplo.test', role: 'migrador', authenticated: true });
  });

  it('rolls back when the API refuses to drop the last admin', async () => {
    const { fixture, element, select } = await setup();
    fixture.componentInstance.changeRole(people[1], 'migrador');
    fixture.detectChanges();
    expect(select(1).value).toBe('migrador');
    http.expectOne('/api/users/id-ana/role').flush({ error: 'last_admin', message: 'last admin', details: [] }, { status: 409, statusText: 'Conflict' });
    await settle(fixture);
    expect(select(1).value).toBe('admin');
    expect(select(1).disabled).toBe(false);
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('No puedes quitar el último administrador.');
  });

  it('reveals an email in place for the pinned admin, without storing it', async () => {
    const { fixture, element, rows } = await setup(true);
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.placeholder).toBe('Buscar por correo o nombre');
    const buttons = element.querySelectorAll<HTMLButtonElement>('.reveal');
    expect(buttons.length).toBe(3);
    expect(buttons[2].getAttribute('aria-label')).toBe('Ver correo completo de usuario sin nombre');
    expect(element.querySelectorAll('select.role')[2].getAttribute('aria-label')).toBe('Rol de usuario sin nombre');
    expect(element.querySelectorAll('select.role')[1].getAttribute('aria-label')).toBe('Rol de Ana Pérez');
    buttons[1].click();
    fixture.detectChanges();
    expect(buttons[1].disabled).toBe(true);
    fixture.componentInstance.reveal(people[1]);
    const request = http.expectOne('/api/users/id-ana/reveal');
    expect(request.request.method).toBe('POST');
    request.flush({ id: 'id-ana', email: 'ana@ejemplo.test' });
    await settle(fixture);
    expect(rows()[1].querySelector('.revealed')?.textContent).toBe('ana@ejemplo.test');
    expect(rows()[1].querySelector('[aria-label="Ver correo completo de Ana Pérez"]')).toBeNull();
    expect(rows()[0].querySelector('.reveal')).not.toBeNull();
    expect(rows()[1].querySelector('[aria-live="polite"]')?.textContent).toBe('ana@ejemplo.test');
    fixture.componentInstance.reveal(people[1]);
    http.expectNone('/api/users/id-ana/reveal');
    expect(JSON.stringify({ ...localStorage, ...sessionStorage })).not.toContain('ana@ejemplo.test');

    fixture.componentInstance.pageIndex.set(1);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=20').flush([], total(23));
    await settle(fixture);
    fixture.componentInstance.pageIndex.set(0);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=0').flush(people, total(23));
    await settle(fixture);
    expect(rows()[1].querySelector('.revealed')?.textContent).toBe('ana@ejemplo.test');

    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
    rows()[1].querySelector<HTMLButtonElement>('[aria-label="Copiar correo de Ana Pérez"]')?.click();
    expect(writeText).toHaveBeenCalledWith('ana@ejemplo.test');
    await fixture.componentInstance.copyEmail(people[0]);
    expect(writeText).toHaveBeenCalledOnce();
    writeText.mockRejectedValueOnce(new Error('bloqueado'));
    await fixture.componentInstance.copyEmail(people[1]);

    rows()[1].querySelector<HTMLButtonElement>('[aria-label="Ocultar correo de Ana Pérez"]')?.click();
    await settle(fixture);
    expect(rows()[1].querySelector('.revealed')).toBeNull();
    expect(rows()[1].textContent).toContain('an•••@ej•••.test');
  });

  it('explains when another admin may not reveal emails', async () => {
    const { fixture, element } = await setup(true);
    fixture.componentInstance.reveal(people[2]);
    http.expectOne('/api/users/id-luis/reveal').flush({ error: 'reveal_forbidden', message: 'x', details: [] }, { status: 403, statusText: 'Forbidden' });
    await settle(fixture);
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('Solo el administrador fijado');
    expect(fixture.componentInstance.revealed().size).toBe(0);
  });

  it('does not call reveal without the permission', async () => {
    const { fixture } = await setup();
    fixture.componentInstance.reveal(people[1]);
    http.expectNone('/api/users/id-ana/reveal');
  });
});

describe('user labels', () => {
  it('describes activity and failures', () => {
    expect(activityLabel(undefined)).toBe('—');
    expect(activityLabel({ migrations: 3, projects: 0, failed: 0, lastActivityAt: null })).toBe('3');
    expect(activityLabel({ migrations: 14, projects: 2, failed: 1, lastActivityAt: null })).toBe('14 · 2 proy.');
    expect(failedLabel(1)).toBe('1 fallo');
    expect(failedLabel(3)).toBe('3 fallos');
  });

  it('describes the tour state', () => {
    expect(tourLabel(null)).toBe('—');
    expect(tourLabel(undefined)).toBe('—');
    expect(tourLabel({ status: 'completed', step: 6, version: 1 })).toBe('Completado');
    expect(tourLabel({ status: 'skipped', step: 2, version: 1 })).toBe('Saltado');
    expect(tourLabel({ status: 'started', step: 0, version: 1 })).toBe('En curso · paso 1');
  });
});
