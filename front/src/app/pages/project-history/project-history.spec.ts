import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MatPaginator } from '@angular/material/paginator';
import { By } from '@angular/platform-browser';
import { provideRouter } from '@angular/router';
import { makeProject, signInAs } from '../../core/testing';
import { ProjectHistory, shortId, sortProjects } from './project-history';

describe('ProjectHistory', () => {
  const older = makeProject({ id: 'P20261204-00000001', createdAt: '2026-12-04T10:00:00Z' });
  const newer = makeProject({ id: 'P20261205-00000002', createdAt: '2026-12-05T10:00:00Z', request: { ...older.request, projectName: 'facturacion' } }, 'failed');

  it('sorts by project name and date', () => {
    expect(sortProjects([newer, older], { active: 'name', direction: 'asc' }).map((item) => item.id)).toEqual([older.id, newer.id]);
    expect(sortProjects([older, newer], { active: 'createdAt', direction: 'desc' }).map((item) => item.id)).toEqual([newer.id, older.id]);
    const blocked = { ...older, id: 'P-bloqueado', metrics: { ...older.metrics!, warnings: 1, blocking: 1 } };
    expect(sortProjects([newer, blocked], { active: 'warnings', direction: 'desc' }).map((item) => item.id)).toEqual([blocked.id, newer.id]);
  });

  it('shows the id without its date prefix', () => {
    expect(shortId('P20261205-1a2b3c4d5e6f7a8b')).toBe('1a2b3c4d5e6f7a8b');
  });

  it('renders rows from the API and links to the detail', async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(ProjectHistory);
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200').flush([older, newer]);
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    const rows = element.querySelectorAll('tr.row');
    expect(rows.length).toBe(2);
    expect(rows[0].querySelector('a')?.getAttribute('href')).toBe(`/historial/proyectos/${newer.id}`);
    expect(rows[0].textContent).toContain('facturacion');
    expect(rows[0].textContent).toContain('Fallida');
    expect(rows[1].textContent).toContain('95%');
    expect(element.querySelector('.board-head')?.textContent).toContain('2 proyectos');
    expect([...element.querySelectorAll('mg-mode-switch a')].map((link) => link.textContent?.trim())).toEqual(['Archivos', 'Proyectos']);

    fixture.componentInstance.status.set('done');
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200&status=done').flush([]);
    await fixture.whenStable();
    expect(element.textContent).toContain('No hay proyectos con ese filtro.');
  });

  it('pages on the server when the API reports a total', async () => {
    const total = { headers: { 'X-Total-Count': '33' } };
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(ProjectHistory);
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200').flush([newer, older], total);
    await new Promise((resolve) => setTimeout(resolve));
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=10&offset=0').flush([newer, older], total);
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    const paginator = fixture.debugElement.query(By.directive(MatPaginator)).componentInstance as MatPaginator;
    expect(paginator.length).toBe(33);
    expect(element.querySelector('.board-head')?.textContent).toContain('33 proyectos');
    expect(element.querySelector('.mat-sort-header-disabled')).not.toBeNull();

    paginator.nextPage();
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=10&offset=10').flush([older], total);
    await fixture.whenStable();
    fixture.detectChanges();
    expect(element.querySelectorAll('tr.row').length).toBe(1);
  });

  it('keeps client-side paging without a total', async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(ProjectHistory);
    fixture.componentInstance.pageSize.set(1);
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200').flush([older, newer]);
    await fixture.whenStable();
    fixture.detectChanges();
    const paginator = fixture.debugElement.query(By.directive(MatPaginator)).componentInstance as MatPaginator;
    const element: HTMLElement = fixture.nativeElement;
    expect(paginator.length).toBe(2);

    paginator.nextPage();
    fixture.detectChanges();
    http.expectNone((request) => request.url === '/api/projects');
    expect(element.querySelectorAll('tr.row').length).toBe(1);
    expect(element.querySelector('.mat-sort-header-disabled')).toBeNull();
  });

  it('lists every project for admins with an owner column', async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    await signInAs('admin');
    const http = TestBed.inject(HttpTestingController);
    const fixture = TestBed.createComponent(ProjectHistory);
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200').flush([older]);
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    expect([...element.querySelectorAll('.scope mat-button-toggle')].map((toggle) => toggle.textContent?.trim())).toEqual(['Míos', 'Todos']);

    fixture.debugElement.query(By.css('.scope')).triggerEventHandler('change', { value: 'all' });
    fixture.detectChanges();
    http.expectOne('/api/projects?limit=200&scope=all').flush([{ ...older, owner: 'lu•••@ej•••.test', ownerName: 'Luis Gómez' }]);
    await fixture.whenStable();
    fixture.detectChanges();
    expect(element.querySelector('td.mat-column-owner')?.textContent?.trim()).toBe('Luis Gómez');
  });

  describe('empty states', () => {
    beforeEach(() => TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] }));

    async function render(rows: unknown[] = []) {
      const http = TestBed.inject(HttpTestingController);
      const fixture = TestBed.createComponent(ProjectHistory);
      fixture.detectChanges();
      http.expectOne('/api/projects?limit=200').flush(rows);
      await fixture.whenStable();
      fixture.detectChanges();
      const element: HTMLElement = fixture.nativeElement;
      return { http, fixture, element, state: () => element.querySelector('.empty-state') };
    }

    it('invites a migrador without history to migrate', async () => {
      await signInAs('migrador');
      const { state } = await render();
      expect(state()?.getAttribute('aria-live')).toBe('polite');
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Aún no has migrado ningún proyecto');
      expect(state()?.querySelector('a')?.getAttribute('href')).toBe('/migrar/proyecto');
    });

    it('keeps the filter message when a status is selected', async () => {
      await signInAs('migrador');
      const { http, fixture, state } = await render();
      fixture.debugElement.query(By.css('.status-filter')).triggerEventHandler('change', { value: 'failed' });
      fixture.detectChanges();
      http.expectOne('/api/projects?limit=200&status=failed').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.textContent?.trim()).toBe('No hay proyectos con ese filtro.');
      expect(state()?.querySelector('a')).toBeNull();
    });

    it('gives auditors a neutral text and a way to see everyone', async () => {
      await signInAs('auditor');
      const { http, fixture, state } = await render();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('No hay proyectos a tu nombre');
      expect(state()?.querySelector('a')).toBeNull();

      (state()?.querySelector('button') as HTMLButtonElement).click();
      fixture.detectChanges();
      expect(fixture.componentInstance.scope()).toBe('all');
      http.expectOne('/api/projects?limit=200&scope=all').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Todavía no hay proyectos registrados');
      expect(state()?.querySelector('a, button')).toBeNull();
    });

    it('does not tell an admin looking at Todos that they never migrated', async () => {
      await signInAs('admin');
      const { http, fixture, state } = await render();
      expect(state()?.querySelector('a')?.getAttribute('href')).toBe('/migrar/proyecto');

      fixture.debugElement.query(By.css('.scope')).triggerEventHandler('change', { value: 'all' });
      fixture.detectChanges();
      http.expectOne('/api/projects?limit=200&scope=all').flush([]);
      await fixture.whenStable();
      fixture.detectChanges();
      expect(state()?.querySelector('.empty-title')?.textContent).toContain('Todavía no hay proyectos registrados');
      expect(state()?.querySelector('a')).toBeNull();
    });

    it('shows the empty state only without rows', async () => {
      await signInAs('migrador');
      const { element } = await render([older]);
      expect(element.querySelector('.empty-state')).toBeNull();
    });
  });
});
