import { DOCUMENT } from '@angular/common';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Auth, type Me, initials, signInUrl } from './auth';

describe('Auth', () => {
  let auth: Auth;
  let http: HttpTestingController;
  const assign = vi.fn();

  beforeEach(() => {
    assign.mockReset();
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), { provide: DOCUMENT, useValue: { location: { assign } } }],
    });
    auth = TestBed.inject(Auth);
    http = TestBed.inject(HttpTestingController);
  });

  async function signIn(me: Me | null, status = 200): Promise<Me | null> {
    const loading = auth.load();
    const request = http.expectOne('/api/me');
    if (status === 200) request.flush(me);
    else request.flush({ error: status === 401 ? 'unauthenticated' : 'not_found', message: 'x', details: [] }, { status, statusText: 'x' });
    return loading;
  }

  it('takes identity and role from /api/me', async () => {
    await signIn({ user: 'ana@ejemplo.test', role: 'admin', authenticated: true, displayName: 'Ana Pérez' });
    expect(auth.profile()?.user).toBe('ana@ejemplo.test');
    expect(auth.name()).toBe('Ana Pérez');
    expect(auth.isAdmin()).toBe(true);
    expect(auth.canMigrate()).toBe(true);
    expect(auth.canSeeAll()).toBe(true);
    expect(auth.home()).toBe('/migrar');
  });

  it('asks the API only once until refreshed', async () => {
    await signIn({ user: 'ana@ejemplo.test', role: 'migrador', authenticated: true });
    await auth.load();
    http.expectNone('/api/me');
    expect(auth.name()).toBe('ana@ejemplo.test');
    expect(auth.canSeeAll()).toBe(false);

    const refreshed = auth.refresh();
    http.expectOne('/api/me').flush({ user: 'ana@ejemplo.test', role: 'auditor', authenticated: true });
    await refreshed;
    expect(auth.canMigrate()).toBe(false);
    expect(auth.canSeeAll()).toBe(true);
    expect(auth.home()).toBe('/historial');
  });

  it('treats an anonymous answer, a 401 or a missing endpoint as signed out', async () => {
    await signIn({ user: 'anonymous', role: 'migrador', authenticated: false });
    expect(auth.profile()).toBeNull();
    expect(auth.canMigrate()).toBe(false);

    auth.expire();
    expect(await signIn(null, 401)).toBeNull();
    auth.expire();
    expect(await signIn(null, 404)).toBeNull();
    expect(auth.role()).toBeNull();
  });

  it('signs out through the proxy', async () => {
    await signIn({ user: 'ana@ejemplo.test', role: 'admin', authenticated: true });
    auth.signOut();
    expect(assign).toHaveBeenCalledWith('/oauth2/sign_out?rd=/');
    expect(auth.profile()).toBeNull();
  });

  it('builds the Google link with a safe, encoded return path', () => {
    expect(signInUrl('/historial/proyectos?estado=done&x=1')).toBe('/oauth2/start?rd=%2Fhistorial%2Fproyectos%3Festado%3Ddone%26x%3D1');
    expect(signInUrl('//evil.example')).toBe('/oauth2/start?rd=%2Fmigrar');
    expect(signInUrl('https://evil.example')).toBe('/oauth2/start?rd=%2Fmigrar');
    expect(signInUrl(undefined)).toBe('/oauth2/start?rd=%2Fmigrar');
  });

  it('builds initials from a name or an email', () => {
    expect(initials('Carolina  Pardo Ruiz')).toBe('CP');
    expect(initials('laura.mendez@ejemplo.test')).toBe('LM');
  });
});
