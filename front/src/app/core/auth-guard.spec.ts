import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { type ActivatedRouteSnapshot, type CanActivateFn, Router, type RouterStateSnapshot, type UrlTree, convertToParamMap, provideRouter } from '@angular/router';
import type { Me } from './auth';
import { adminGuard, authGuard, guestGuard, migrateGuard } from './auth-guard';

describe('guards', () => {
  const route = {} as ActivatedRouteSnapshot;
  const state = { url: '/historial' } as RouterStateSnapshot;

  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
  });

  async function run(guard: CanActivateFn, me: Me | null, at = route): Promise<string | boolean> {
    const result = TestBed.runInInjectionContext(() => guard(at, state)) as Promise<boolean | UrlTree>;
    const request = TestBed.inject(HttpTestingController).expectOne('/api/me');
    if (me) request.flush(me);
    else request.flush({ error: 'unauthenticated', message: 'x', details: [] }, { status: 401, statusText: 'Unauthorized' });
    const value = await result;
    return typeof value === 'boolean' ? value : TestBed.inject(Router).serializeUrl(value);
  }

  const as = (role: Me['role']): Me => ({ user: `${role}@ejemplo.test`, role, authenticated: true });

  it('sends signed out users to the login with a return url', async () => {
    expect(await run(authGuard, null)).toBe('/ingresar?volver=%2Fhistorial');
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    expect(await run(authGuard, { user: 'anonymous', role: 'migrador', authenticated: false })).toBe('/ingresar?volver=%2Fhistorial');
  });

  it('lets everyone in when the API runs without login', async () => {
    const local: Me = { user: 'anonymous', role: 'migrador', authenticated: false, loginRequired: false };
    expect(await run(authGuard, local)).toBe(true);
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    expect(await run(guestGuard, local, { queryParamMap: convertToParamMap({}) } as ActivatedRouteSnapshot)).toBe('/migrar');
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    expect(await run(authGuard, { ...local, loginRequired: true })).toBe('/ingresar?volver=%2Fhistorial');
  });

  it('lets authenticated users through', async () => {
    expect(await run(authGuard, as('auditor'))).toBe(true);
  });

  it('skips the login for users who already have a session', async () => {
    const login = (volver?: string) => ({ queryParamMap: convertToParamMap(volver ? { volver } : {}) }) as ActivatedRouteSnapshot;
    const reset = () => {
      TestBed.resetTestingModule();
      TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    };
    expect(await run(guestGuard, null, login('/reglas'))).toBe(true);
    reset();
    expect(await run(guestGuard, as('migrador'), login('/reglas?regla=COBOL-MOVE'))).toBe('/reglas?regla=COBOL-MOVE');
    reset();
    expect(await run(guestGuard, as('auditor'), login('//evil.example'))).toBe('/historial');
    reset();
    expect(await run(guestGuard, as('admin'), login())).toBe('/migrar');
  });

  it('keeps auditors away from Migrar', async () => {
    expect(await run(migrateGuard, as('auditor'))).toBe('/historial');
  });

  it('opens Usuarios only to admins', async () => {
    expect(await run(adminGuard, as('migrador'))).toBe('/migrar');
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    expect(await run(adminGuard, as('admin'))).toBe(true);
  });
});
