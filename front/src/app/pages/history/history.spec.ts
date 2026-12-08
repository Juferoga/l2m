import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MatPaginator } from '@angular/material/paginator';
import { By } from '@angular/platform-browser';
import { provideRouter } from '@angular/router';
import { makeJob, signInAs } from '../../core/testing';
import { History, sortJobs } from './history';

describe('History', () => {
  const older = makeJob({ id: '20261203-00000001', createdAt: '2026-12-03T10:00:00Z' });
  const newer = makeJob({ id: '20261204-00000002', createdAt: '2026-12-04T10:00:00Z', status: 'failed', metrics: { totalMs: 9 } });

  it('sorts by column and direction', () => {
    expect(sortJobs([older, newer], { active: 'createdAt', direction: 'desc' }).map((job) => job.id)).toEqual([newer.id, older.id]);
    expect(sortJobs([newer, older], { active: 'totalMs', direction: 'asc' }).map((job) => job.id)).toEqual([older.id, newer.id]);
    expect(sortJobs([newer, older], { active: 'id', direction: '' }).map((job) => job.id)).toEqual([newer.id, older.id]);
  });

  it('marks migrations with blocking pending items and sorts them first', async () => {
    const blocked = makeJob({ id: '20261205-00000003', metrics: { ...older.metrics!, warnings: 2, blocking: 1 } });
    expect(sortJobs([older, blocked], { active: 'warnings', direction: 'desc' }).map((job) => job.id)).toEqual([blocked.id, older.id]);

    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(History);
    fixture.detectChanges();
    http.expectOne('/api/migrations?limit=200').flush([older, blocked]);
    await fixture.whenStable();
    const marks = [...(fixture.nativeElement as HTMLElement).querySelectorAll('.status.blocking')];
    expect(marks.length).toBe(1);
    expect(marks[0].textContent).toContain('1 bloqueante');
    expect(marks[0].getAttribute('title')).toBe('La migración tiene 1 pendiente bloqueante: el código generado no se comporta igual al original.');
  });

  it('renders rows and shows the offline state', async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(History);
    fixture.detectChanges();
    http.expectOne('/api/migrations?limit=200').flush([older, newer]);
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    expect(element.querySelectorAll('tr.row').length).toBe(2);
    expect(element.querySelector('tr.row a')?.textContent).toContain(newer.id);

    fixture.componentInstance.status.set('failed');
    fixture.detectChanges();
    http.expectOne('/api/migrations?limit=200&status=failed').flush(null, { status: 502, statusText: 'Bad Gateway' });
    await fixture.whenStable();
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('API no disponible');
  });

  describe('with a total reported by the API', () => {
    const total = { headers: { 'X-Total-Count': '45' } };

    async function setup() {
      TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
      const http = TestBed.inject(HttpTestingController);
      const fixture = TestBed.createComponent(History);
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=200').flush([older, newer], total);
      await new Promise((resolve) => setTimeout(resolve));
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=10&offset=0').flush([newer, older], total);
      await fixture.whenStable();
      fixture.detectChanges();
      return { http, fixture, element: fixture.nativeElement as HTMLElement };
    }

    it('sends limit and offset and takes the length from the total', async () => {
      const { http, fixture, element } = await setup();
      const paginator = fixture.debugElement.query(By.directive(MatPaginator)).componentInstance as MatPaginator;
      expect(paginator.length).toBe(45);
      expect(element.querySelectorAll('tr.row').length).toBe(2);
      expect(element.querySelector('.board-head')?.textContent).toContain('45 migraciones');

      paginator.nextPage();
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=10&offset=10').flush([older], total);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(element.querySelectorAll('tr.row').length).toBe(1);
      expect(paginator.length).toBe(45);
    });

    it('resets to the first page when the filter changes and disables sorting', async () => {
      const { http, fixture, element } = await setup();
      fixture.componentInstance.pageIndex.set(2);
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=10&offset=20').flush([older], total);
      await fixture.whenStable();

      fixture.debugElement.query(By.css('mat-button-toggle-group')).triggerEventHandler('change', { value: 'failed' });
      fixture.detectChanges();
      expect(fixture.componentInstance.pageIndex()).toBe(0);
      http.expectOne('/api/migrations?limit=10&offset=0&status=failed').flush([newer], { headers: { 'X-Total-Count': '1' } });
      await fixture.whenStable();
      fixture.detectChanges();
      expect(element.querySelector('.board-head')?.textContent).toContain('1 migraciones');
      expect(element.querySelector('.mat-sort-header-disabled')).not.toBeNull();
    });
  });

  it('keeps client-side paging and sorting without a total', async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(History);
    fixture.componentInstance.pageSize.set(1);
    fixture.detectChanges();
    http.expectOne('/api/migrations?limit=200').flush([older, newer]);
    await fixture.whenStable();
    fixture.detectChanges();
    const paginator = fixture.debugElement.query(By.directive(MatPaginator)).componentInstance as MatPaginator;
    const element: HTMLElement = fixture.nativeElement;
    expect(paginator.length).toBe(2);
    expect(element.querySelector('tr.row a')?.textContent).toContain(newer.id);

    paginator.nextPage();
    fixture.detectChanges();
    http.expectNone((request) => request.url === '/api/migrations');
    expect(element.querySelector('tr.row a')?.textContent).toContain(older.id);
    expect(element.querySelector('.mat-sort-header-disabled')).toBeNull();
  });

  describe('scope', () => {
    beforeEach(() => TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] }));

    it('lets auditors list every job and shows the owner', async () => {
      await signInAs('auditor');
      const http = TestBed.inject(HttpTestingController);
      const fixture = TestBed.createComponent(History);
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=200').flush([newer], { headers: { 'X-Total-Count': '1' } });
      await new Promise((resolve) => setTimeout(resolve));
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=10&offset=0').flush([newer], { headers: { 'X-Total-Count': '1' } });
      await fixture.whenStable();
      fixture.detectChanges();
      const element: HTMLElement = fixture.nativeElement;
      expect([...element.querySelectorAll('.scope mat-button-toggle')].map((toggle) => toggle.textContent?.trim())).toEqual(['Mías', 'Todas']);
      expect(element.querySelector('th.mat-column-owner')).toBeNull();

      fixture.componentInstance.pageIndex.set(1);
      fixture.debugElement.query(By.css('.scope')).triggerEventHandler('change', { value: 'all' });
      fixture.detectChanges();
      expect(fixture.componentInstance.pageIndex()).toBe(0);
      http.expectOne('/api/migrations?limit=10&offset=0&scope=all').flush([{ ...newer, owner: 'an•••@ej•••.test', ownerName: 'Ana Pérez', ownerSelf: false }, { ...older, owner: 'lu•••@ej•••.test', ownerSelf: false }], { headers: { 'X-Total-Count': '2' } });
      await fixture.whenStable();
      fixture.detectChanges();
      expect(element.querySelector('th.mat-column-owner')?.textContent).toContain('Dueño');
      expect([...element.querySelectorAll('td.mat-column-owner')].map((cell) => cell.textContent?.trim())).toEqual(['Ana Pérez', 'lu•••@ej•••.test']);

      fixture.debugElement.query(By.css('.status-filter')).triggerEventHandler('change', { value: 'failed' });
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=10&offset=0&status=failed&scope=all').flush([], { headers: { 'X-Total-Count': '0' } });
    });

    it('hides the toggle from migradores', async () => {
      await signInAs('migrador');
      const fixture = TestBed.createComponent(History);
      fixture.detectChanges();
      TestBed.inject(HttpTestingController).expectOne('/api/migrations?limit=200').flush([older]);
      await fixture.whenStable();
      expect(fixture.nativeElement.querySelector('.scope')).toBeNull();
    });
  });

  describe('empty states', () => {
    beforeEach(() => TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] }));

    async function render(rows: unknown[] = []) {
      const http = TestBed.inject(HttpTestingController);
      const fixture = TestBed.createComponent(History);
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=200').flush(rows);
      await fixture.whenStable();
      fixture.detectChanges();
      const element: HTMLElement = fixture.nativeElement;
      return { http, fixture, element, state: () => element.querySelector('.empty-state') };
    }

    it('invites a migrador without history to migrate', async () => {
      await signInAs('migrador');
      const { state } = await render();
      expect(state()?.getAttribute('aria-live')).toBe('polite');
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Aún no has migrado nada');
      expect(state()?.querySelector('a')?.getAttribute('href')).toBe('/migrar');
    });

    it('keeps the filter message when a status is selected', async () => {
      await signInAs('migrador');
      const { http, fixture, state } = await render();
      fixture.debugElement.query(By.css('.status-filter')).triggerEventHandler('change', { value: 'failed' });
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=200&status=failed').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.textContent?.trim()).toBe('No hay migraciones con ese filtro.');
      expect(state()?.querySelector('a')).toBeNull();
    });

    it('gives auditors a neutral text and a way to see everyone', async () => {
      await signInAs('auditor');
      const { http, fixture, state } = await render();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('No hay migraciones a tu nombre');
      expect(state()?.querySelector('a')).toBeNull();

      (state()?.querySelector('button') as HTMLButtonElement).click();
      fixture.detectChanges();
      expect(fixture.componentInstance.scope()).toBe('all');
      http.expectOne('/api/migrations?limit=200&scope=all').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Todavía no hay migraciones registradas');
      expect(state()?.querySelector('a, button')).toBeNull();
    });

    it('does not tell an admin looking at Todas that they never migrated', async () => {
      await signInAs('admin');
      const { http, fixture, state } = await render();
      expect(state()?.querySelector('a')?.getAttribute('href')).toBe('/migrar');

      fixture.debugElement.query(By.css('.scope')).triggerEventHandler('change', { value: 'all' });
      fixture.detectChanges();
      http.expectOne('/api/migrations?limit=200&scope=all').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Todavía no hay migraciones registradas');
      expect(state()?.querySelector('a')).toBeNull();
    });

    it('shows the empty state only without rows', async () => {
      await signInAs('migrador');
      const { element } = await render([older]);
      expect(element.querySelector('.empty-state')).toBeNull();
    });
  });
});
