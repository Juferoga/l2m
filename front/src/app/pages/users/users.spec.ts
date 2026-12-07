import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import type { User } from '../../core/models';
import { signInAs } from '../../core/testing';
import { SEARCH_DEBOUNCE_MS, Users } from './users';

describe('Users', () => {
  const people: User[] = [
    { email: 'plataforma@ejemplo.test', role: 'admin', createdAt: '2026-11-01T10:00:00Z', pinned: true },
    { email: 'ana@ejemplo.test', displayName: 'Ana Pérez', role: 'admin', createdAt: '2026-11-02T10:00:00Z', lastSeenAt: '2026-12-04T10:00:00Z', pinned: false },
    { email: 'luis+qa@ejemplo.test', role: 'migrador', createdAt: '2026-11-03T10:00:00Z', pinned: false },
  ];
  const total = (count: number) => ({ headers: { 'X-Total-Count': String(count) } });
  let http: HttpTestingController;

  async function setup() {
    TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    await signInAs('admin', 'ana@ejemplo.test', 'Ana Pérez');
    const fixture = TestBed.createComponent(Users);
    fixture.detectChanges();
    http.expectOne('/api/users?limit=20&offset=0').flush(people, total(23));
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    const select = (index: number) => element.querySelectorAll<HTMLSelectElement>('select.role')[index];
    return { fixture, element, select };
  }

  async function settle(fixture: Awaited<ReturnType<typeof setup>>['fixture']) {
    await fixture.whenStable();
    fixture.detectChanges();
  }

  it('lists users with their role, marks and the total', async () => {
    const { element, select } = await setup();
    const rows = element.querySelectorAll('tr.row');
    expect(rows.length).toBe(3);
    expect(element.querySelector('.board-head')?.textContent).toContain('23 usuarios');
    expect(rows[0].textContent).toContain('fijo');
    expect(select(0).disabled).toBe(true);
    expect(rows[1].textContent).toContain('Ana Pérez');
    expect(rows[1].textContent).toContain('tú');
    expect(select(1).value).toBe('admin');
    expect([...select(2).options].map((option) => option.textContent?.trim())).toEqual(['Administrador', 'Migrador', 'Auditor (solo lectura)']);
    expect(select(2).value).toBe('migrador');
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

  it('changes a role optimistically with an encoded email', async () => {
    const { fixture, select } = await setup();
    fixture.componentInstance.changeRole(people[2], 'auditor');
    fixture.detectChanges();
    expect(select(2).value).toBe('auditor');
    expect(select(2).disabled).toBe(true);
    const request = http.expectOne('/api/users/luis%2Bqa%40ejemplo.test/role');
    expect(request.request.method).toBe('PUT');
    expect(request.request.body).toEqual({ role: 'auditor' });
    request.flush({ ...people[2], role: 'auditor' });
    await settle(fixture);
    expect(select(2).value).toBe('auditor');
    expect(select(2).disabled).toBe(false);
  });

  it('rolls back when the API refuses to drop the last admin', async () => {
    const { fixture, element, select } = await setup();
    fixture.componentInstance.changeRole(people[1], 'migrador');
    fixture.detectChanges();
    expect(select(1).value).toBe('migrador');
    http
      .expectOne('/api/users/ana%40ejemplo.test/role')
      .flush({ error: 'last_admin', message: 'last admin', details: [] }, { status: 409, statusText: 'Conflict' });
    await settle(fixture);
    expect(select(1).value).toBe('admin');
    expect(select(1).disabled).toBe(false);
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('No puedes quitar el último administrador.');
  });
});
