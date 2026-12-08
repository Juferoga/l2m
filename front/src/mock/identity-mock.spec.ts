import { HttpClient, HttpErrorResponse, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { firstValueFrom } from 'rxjs';
import type { Me } from '../app/core/auth';
import type { User } from '../app/core/models';
import { DEV_PROFILES, chooseDevProfile, forgetDevProfile, withDevProfile } from './dev-identity';
import { changeRole, describeMe, withOwner, identityMock, listUsers, obfuscateEmail, recordSurveyResponse, recordTourEvents, resetIdentityMock, revealEmail, surveySummary, tourSummary } from './identity-mock';
import { type MockError, listProjects } from './project-mock';

function rejection(run: () => unknown): MockError {
  try {
    run();
  } catch (error) {
    return error as MockError;
  }
  throw new Error('expected a rejection');
}

const [laura, andres, carolina] = DEV_PROFILES.map((profile) => profile.user);

function idOf(email: string): string {
  return listUsers('', 200, 0).items.find((user) => user.displayName === DEV_PROFILES.find((profile) => profile.user === email)?.displayName)!.id;
}

describe('identity mock', () => {
  beforeEach(() => {
    resetIdentityMock();
    sessionStorage.clear();
  });

  it('applies the chosen dev profile only to anonymous answers', () => {
    const anonymous = { user: 'anonymous', role: 'migrador' as const, authenticated: false };
    expect(withDevProfile(anonymous)).toEqual(anonymous);
    chooseDevProfile(DEV_PROFILES[2]);
    expect(withDevProfile(anonymous)).toEqual(DEV_PROFILES[2]);
    const real = { user: 'ana@ejemplo.test', role: 'admin' as const, authenticated: true };
    expect(withDevProfile(real)).toBe(real);
    forgetDevProfile();
    expect(withDevProfile(anonymous)).toEqual(anonymous);
  });

  it('obfuscates emails as the contract says', () => {
    expect(obfuscateEmail('ana@example.com')).toBe('an•••@ex•••.com');
    expect(obfuscateEmail('jo@gmail.com')).toBe('j•••@gm•••.com');
    expect(obfuscateEmail('laura.mendez@demo.local')).toBe('la•••@de•••.local');
    expect(obfuscateEmail('a@x.io')).toBe('•••@•••.io');
    expect(obfuscateEmail('ab@xy.io')).toBe('a•••@x•••.io');
    expect(obfuscateEmail('ñandú@bogotá.co')).toBe('ña•••@bo•••.co');
    expect(obfuscateEmail('a@b.co.uk')).toBe('•••@b.•••.uk');
    expect(obfuscateEmail('sin-arroba')).toBe('si•••');
  });

  it('searches and pages users with a total, obfuscated and marked for the viewer', () => {
    const all = listUsers('', 2, 0);
    expect(all.items.length).toBe(2);
    expect(all.total).toBeGreaterThan(2);
    expect(listUsers('carolina', 20, 0).items.map((user) => user.role)).toEqual(['auditor']);
    const [me] = listUsers('laura', 20, 0, laura).items;
    expect(me.email).toBe('la•••@de•••.local');
    expect(me.self).toBe(true);
    expect(me.activity?.migrations).toBe(14);
    expect(me.tour).toBeNull();
    expect(listUsers('', 200, 0, laura).items.find((user) => user.displayName === 'Diana Castro')?.tour).toEqual({ status: 'completed', step: 6, version: 1 });
  });

  it('searches by email only for the admin who may reveal', () => {
    expect(listUsers('felipe.ortiz', 20, 0, laura).total).toBe(1);
    expect(listUsers('felipe.ortiz', 20, 0, andres).total).toBe(0);
  });

  it('answers the role conflicts of the contract by id', () => {
    expect(rejection(() => changeRole(listUsers('plataforma', 1, 0).items[0].id, 'migrador')).code).toBe('admin_pinned');
    expect(rejection(() => changeRole(idOf(laura), 'migrador')).code).toBe('admin_pinned');
    expect(rejection(() => changeRole('nadie', 'admin')).status).toBe(404);
    expect(rejection(() => changeRole(idOf(andres), 'root')).status).toBe(400);
    expect(changeRole(idOf(andres), 'admin').role).toBe('admin');
    expect(rejection(() => changeRole(idOf(andres), 'migrador')).code).toBe('last_admin');
    expect(changeRole(idOf(carolina), 'admin', carolina)).toMatchObject({ role: 'admin', self: true });
    expect(changeRole(idOf(andres), 'migrador').role).toBe('migrador');
  });

  it('reveals emails only to the pinned admin', () => {
    expect(revealEmail(idOf(andres), laura)).toEqual({ id: idOf(andres), email: andres });
    expect(rejection(() => revealEmail(idOf(andres), andres)).code).toBe('forbidden');
    expect(rejection(() => revealEmail('nadie', laura)).status).toBe(404);
    changeRole(idOf(andres), 'admin');
    expect(rejection(() => revealEmail(idOf(laura), andres)).code).toBe('reveal_forbidden');
    expect(describeMe(DEV_PROFILES[0]).revealEmails).toBe(true);
    expect(describeMe(DEV_PROFILES[1]).revealEmails).toBe(false);
  });

  it('shows owners like the API: name, masked email, also for the viewer', () => {
    expect(withOwner({ id: 'a', owner: andres }, laura)).toEqual({ id: 'a', owner: 'an•••@de•••.local', ownerName: 'Andrés Rojas', ownerSelf: false });
    expect(withOwner({ id: 'b' }, laura)).toEqual({ id: 'b', owner: obfuscateEmail(laura), ownerName: 'Laura Méndez', ownerSelf: true });
    expect(withOwner({ id: 'c', owner: 'anonymous' }, undefined)).toEqual({ id: 'c', owner: 'anonymous', ownerName: undefined, ownerSelf: false });
    const real = { id: 'd', owner: 'x•••@y•••.co', ownerSelf: false };
    expect(withOwner(real, laura)).toBe(real);
  });

  it('keeps the tour state like the API', () => {
    const tour = () => describeMe(DEV_PROFILES[1]).journeys?.tour;
    expect(tour()).toBeNull();
    recordTourEvents('principal', { version: 1, events: [{ step: 0, action: 'started' }] }, andres);
    expect(tour()).toEqual({ key: 'principal', version: 1, status: 'started', step: 0 });
    recordTourEvents('principal', { version: 1, events: [{ step: 3, action: 'step' }, { step: 1, action: 'step' }, { step: 3, action: 'replayed' }] }, andres);
    expect(tour()?.step).toBe(3);
    recordTourEvents('principal', { version: 1, events: [{ step: 4, action: 'skipped' }] }, andres);
    expect(tour()).toMatchObject({ status: 'skipped', step: 4 });
    recordTourEvents('principal', { version: 1, events: [{ step: 0, action: 'started' }, { step: 6, action: 'completed' }, { step: 5, action: 'step' }] }, andres);
    expect(tour()).toMatchObject({ status: 'skipped', step: 4 });
    recordTourEvents('principal', { version: 2, events: [{ step: 0, action: 'started' }] }, andres);
    expect(tour()).toMatchObject({ version: 2, status: 'started', step: 0 });
    recordTourEvents('principal', { version: 2, events: [{ step: 6, action: 'completed' }] }, carolina);
    expect(describeMe(DEV_PROFILES[2]).journeys?.tour).toMatchObject({ status: 'completed', step: 6 });
    recordTourEvents('principal', { version: 1, events: [{ step: 1, action: 'step' }] }, undefined);
  });

  it('validates tour events', () => {
    expect(rejection(() => recordTourEvents('otro', { version: 1, events: [{ step: 0, action: 'started' }] }, andres)).status).toBe(404);
    expect(rejection(() => recordTourEvents('principal', { version: 0, events: [{ step: 0, action: 'started' }] }, andres)).code).toBe('validation_error');
    expect(rejection(() => recordTourEvents('principal', { version: 1, events: [] }, andres)).code).toBe('validation_error');
    expect(rejection(() => recordTourEvents('principal', { version: 1, events: [{ step: 51, action: 'step' }] }, andres)).code).toBe('validation_error');
    expect(rejection(() => recordTourEvents('principal', { version: 1, events: [{ step: 1, action: 'visto' }] }, andres)).code).toBe('validation_error');
    expect(rejection(() => recordTourEvents('principal', null, andres)).code).toBe('validation_error');
  });

  it('summarizes the funnel and the activation for admins', () => {
    expect(rejection(() => tourSummary('principal', andres)).code).toBe('forbidden');
    expect(rejection(() => tourSummary('otro', laura)).status).toBe(404);
    const summary = tourSummary('principal', laura);
    expect(summary).toMatchObject({ key: 'principal', version: 1, users: 7, started: 4, completed: 2, skipped: 1 });
    expect(summary.steps[0]).toEqual({ step: 0, reached: 4 });
    expect(summary.steps.at(-1)).toEqual({ step: 6, reached: 2 });
    expect(summary.activation).toEqual([
      { group: 'completed', users: 2, withSuccess: 2 },
      { group: 'skipped', users: 1, withSuccess: 0 },
      { group: 'started', users: 1, withSuccess: 0 },
      { group: 'none', users: 3, withSuccess: 2 },
    ]);
  });
});

describe('CES survey mock', () => {
  beforeEach(() => resetIdentityMock());

  const doneProject = () => listProjects('done', 50).find((project) => project.request.sourceLanguage === 'cobol' && project.request.targetLanguage === 'java')!.id;
  const failedProject = () => listProjects('failed', 50)[0].id;

  it('offers the survey once to migrators and admins, never to auditors', () => {
    expect(describeMe(DEV_PROFILES[0]).surveys).toEqual({ ces: { due: true } });
    expect(describeMe(DEV_PROFILES[1]).surveys).toEqual({ ces: { due: true } });
    expect(describeMe(DEV_PROFILES[2]).surveys).toEqual({ ces: { due: false } });
    recordSurveyResponse('ces', { version: 1, outcome: 'dismissed', jobId: 'J1', projectId: null }, andres);
    expect(describeMe(DEV_PROFILES[1]).surveys).toEqual({ ces: { due: false } });
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'answered', score: 5, jobId: 'J1', projectId: null }, andres)).code).toBe('survey_not_due');
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'dismissed', jobId: 'J1', projectId: null }, carolina)).code).toBe('forbidden');
    expect(rejection(() => recordSurveyResponse('nps', {}, carolina)).code).toBe('forbidden');
    expect(rejection(() => recordSurveyResponse('nps', {}, laura)).code).toBe('not_found');
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'answered', score: 4, projectId: listProjects('failed', 50)[0].id }, andres)).code).toBe('survey_target_not_done');
  });

  it('validates the body like the contract', () => {
    const invalid = rejection(() => recordSurveyResponse('ces', { version: 2, outcome: 'answered', score: 9, comment: 'x'.repeat(501), jobId: 'J1', projectId: 'P1' }, laura));
    expect(invalid.code).toBe('validation_error');
    expect(invalid.details).toHaveLength(4);
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'dismissed', score: 3, jobId: 'J1' }, laura)).details).toEqual(['score: no va con dismissed']);
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'maybe' }, laura)).details).toContain('outcome: debe ser answered | dismissed');
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'answered', jobId: 'J1' }, laura)).details).toEqual(['score: es obligatorio con answered']);
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'answered', score: 4, projectId: 'nope' }, laura)).code).toBe('survey_target_not_found');
    expect(rejection(() => recordSurveyResponse('ces', { version: 1, outcome: 'answered', score: 4, projectId: failedProject() }, laura)).code).toBe('survey_target_not_done');
    expect(describeMe(DEV_PROFILES[0]).surveys?.ces.due).toBe(true);
  });

  it('holds figures back under five answers, then shows them, by pair and with comments', () => {
    expect(rejection(() => surveySummary('ces', andres)).code).toBe('forbidden');
    expect(rejection(() => surveySummary('nps', laura)).status).toBe(404);
    expect(surveySummary('ces', laura)).toEqual({ version: 1, responses: 4, dismissed: 1, score: null, easy: null, distribution: null, pairs: [], comments: [] });
    recordSurveyResponse('ces', { version: 1, outcome: 'answered', score: 4, comment: '  Fácil con el ejemplo  ', jobId: null, projectId: doneProject() }, laura);
    const summary = surveySummary('ces', laura);
    expect(summary).toMatchObject({ responses: 5, dismissed: 1, score: 5, easy: 0.6, distribution: [0, 0, 1, 1, 1, 1, 1] });
    expect(summary.pairs).toEqual([{ source: 'cobol', target: 'java', responses: 5, score: 5 }]);
    expect(summary.comments?.[0]).toMatchObject({ score: 4, text: 'Fácil con el ejemplo' });
    expect(summary.comments).toHaveLength(3);
    expect(JSON.stringify(summary)).not.toContain('@');
  });
});

describe('identity mock interceptor', () => {
  let http: HttpClient;
  let backend: HttpTestingController;
  const missing = { status: 404, statusText: 'Not Found' };

  beforeEach(() => {
    resetIdentityMock();
    sessionStorage.clear();
    TestBed.configureTestingModule({ providers: [provideHttpClient(withInterceptors([identityMock])), provideHttpClientTesting()] });
    http = TestBed.inject(HttpClient);
    backend = TestBed.inject(HttpTestingController);
  });

  it('answers /api/me with the journeys and the reveal permission of the dev profile', async () => {
    chooseDevProfile(DEV_PROFILES[0]);
    const me = firstValueFrom(http.get<Me>('/api/me'));
    backend.expectOne('/api/me').flush({ user: 'anonymous', role: 'migrador', authenticated: false });
    expect(await me).toMatchObject({ user: laura, revealEmails: true, journeys: { tour: null } });
  });

  it('leaves a real session untouched', async () => {
    const real = { user: 'ana@ejemplo.test', role: 'admin', authenticated: true };
    const me = firstValueFrom(http.get<Me>('/api/me'));
    backend.expectOne('/api/me').flush(real);
    expect(await me).toEqual(real);
  });

  it('simulates the new endpoints when the API lacks them', async () => {
    chooseDevProfile(DEV_PROFILES[0]);
    const users = firstValueFrom(http.get<User[]>('/api/users', { params: { limit: 2, offset: 0 }, observe: 'response' }));
    backend.expectOne((request) => request.url === '/api/users').flush(null, missing);
    const page = await users;
    expect(page.body?.length).toBe(2);
    expect(page.headers.get('X-Total-Count')).toBe('7');

    const id = idOf(andres);
    const revealed = firstValueFrom(http.post(`/api/users/${id}/reveal`, null));
    backend.expectOne(`/api/users/${id}/reveal`).flush(null, missing);
    expect(await revealed).toEqual({ id, email: andres });

    const role = firstValueFrom(http.put<User>(`/api/users/${id}/role`, { role: 'auditor' }));
    backend.expectOne(`/api/users/${id}/role`).flush(null, { status: 403, statusText: 'Forbidden' });
    expect((await role).role).toBe('auditor');

    const events = firstValueFrom(http.post('/api/journeys/tour/principal/events', { version: 1, events: [{ step: 0, action: 'started' }] }, { observe: 'response' }));
    backend.expectOne('/api/journeys/tour/principal/events').flush(null, { status: 401, statusText: 'Unauthorized' });
    expect((await events).status).toBe(204);
    expect(describeMe(DEV_PROFILES[0]).journeys?.tour?.status).toBe('started');

    const summary = firstValueFrom(http.get('/api/journeys/tour/principal/summary'));
    backend.expectOne('/api/journeys/tour/principal/summary').flush(null, missing);
    expect(await summary).toMatchObject({ started: 5 });

    const answer = firstValueFrom(http.post('/api/surveys/ces/responses', { version: 1, outcome: 'dismissed', jobId: 'J1', projectId: null }, { observe: 'response' }));
    backend.expectOne('/api/surveys/ces/responses').flush(null, missing);
    expect((await answer).status).toBe(204);
    const ces = firstValueFrom(http.get('/api/surveys/ces/summary'));
    backend.expectOne('/api/surveys/ces/summary').flush(null, missing);
    expect(await ces).toMatchObject({ responses: 4, dismissed: 2 });
  });

  it('turns simulated rejections into API errors and lets real ones through', async () => {
    chooseDevProfile(DEV_PROFILES[1]);
    const reveal = firstValueFrom(http.post('/api/users/x/reveal', null)).catch((error: HttpErrorResponse) => error);
    backend.expectOne('/api/users/x/reveal').flush(null, missing);
    expect(((await reveal) as HttpErrorResponse).error.error).toBe('forbidden');

    const real = firstValueFrom(http.get('/api/users')).catch((error: HttpErrorResponse) => error);
    backend.expectOne('/api/users').flush({ error: 'forbidden', message: 'x', details: [] }, { status: 403, statusText: 'Forbidden' });
    expect(((await real) as HttpErrorResponse).status).toBe(403);

    forgetDevProfile();
    const anonymous = firstValueFrom(http.get('/api/users')).catch((error: HttpErrorResponse) => error);
    backend.expectOne('/api/users').flush(null, { status: 401, statusText: 'Unauthorized' });
    expect(((await anonymous) as HttpErrorResponse).status).toBe(401);
  });

  it('marks owners on the lists of every user', async () => {
    chooseDevProfile(DEV_PROFILES[0]);
    const list = firstValueFrom(http.get<{ owner?: string; ownerSelf?: boolean }[]>('/api/migrations', { params: { scope: 'all' } }));
    backend.expectOne((request) => request.url === '/api/migrations').flush([{ id: 'x' }, { id: 'y', owner: andres }]);
    expect((await list).map((item) => item.ownerSelf)).toEqual([true, false]);
    const mine = firstValueFrom(http.get('/api/migrations'));
    backend.expectOne('/api/migrations').flush([{ id: 'x' }]);
    expect(await mine).toEqual([{ id: 'x' }]);
  });

  it('passes other routes through', () => {
    http.get('/api/rules').subscribe();
    backend.expectOne('/api/rules').flush({});
  });
});
