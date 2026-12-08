import { DOCUMENT } from '@angular/common';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Auth, type Me, initials, shortHash, signInUrl } from './auth';
import { MigrationDraft } from './migration-draft';
import { Telemetry } from './telemetry';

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

  it('lets telemetry send only with a confirmed session', async () => {
    const telemetry = TestBed.inject(Telemetry);
    telemetry.track('page_view');
    await signIn({ user: 'anonymous', role: 'migrador', authenticated: false });
    expect(telemetry.pending.length).toBe(0);

    auth.expire();
    await signIn({ user: 'ana@ejemplo.test', role: 'migrador', authenticated: true });
    telemetry.track('page_view');
    expect(telemetry.pending.length).toBe(1);

    auth.expire();
    expect(telemetry.pending.length).toBe(0);
  });

  it('signs out through the proxy and forgets the tour kept in this browser', async () => {
    await signIn({ user: 'ana@ejemplo.test', role: 'admin', authenticated: true });
    const draft = TestBed.inject(MigrationDraft);
    draft.file.code.set('DISPLAY "X".');
    draft.project.projectName.set('cooperativa');
    localStorage.setItem('mg.tour.principal.abc', '1:completed');
    localStorage.setItem('mg.sidebar.collapsed', '1');
    auth.signOut();
    expect(assign).toHaveBeenCalledWith('/oauth2/sign_out?rd=/');
    expect(auth.profile()).toBeNull();
    expect(draft.file.code()).toBe('');
    expect(draft.project.projectName()).toBe('');
    expect(localStorage.getItem('mg.tour.principal.abc')).toBeNull();
    expect(localStorage.getItem('mg.sidebar.collapsed')).toBe('1');
    localStorage.removeItem('mg.sidebar.collapsed');
  });

  it('marks the tour on the loaded profile', async () => {
    auth.markJourney({ key: 'principal', version: 1, status: 'started', step: 0 });
    expect(auth.profile()).toBeNull();
    await signIn({ user: 'ana@ejemplo.test', role: 'admin', authenticated: true, journeys: { tour: null } });
    auth.markJourney({ key: 'principal', version: 1, status: 'skipped', step: 2 });
    expect(auth.profile()?.journeys?.tour).toEqual({ key: 'principal', version: 1, status: 'skipped', step: 2 });
  });

  it('marks the survey as offered without reloading the profile', async () => {
    auth.markSurveyOffered();
    expect(auth.profile()).toBeNull();
    await signIn({ user: 'ana@ejemplo.test', role: 'migrador', authenticated: true, surveys: { ces: { due: true } } });
    auth.markSurveyOffered();
    expect(auth.profile()?.surveys).toEqual({ ces: { due: false } });
  });

  it('hashes users into short, stable keys without the email', () => {
    expect(shortHash('ana@ejemplo.test')).toBe(shortHash('ana@ejemplo.test'));
    expect(shortHash('ana@ejemplo.test')).not.toBe(shortHash('luis@ejemplo.test'));
    expect(shortHash('ana@ejemplo.test')).toMatch(/^[0-9a-z]{1,7}$/);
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
