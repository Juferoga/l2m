import { HttpErrorResponse, HttpHeaders, type HttpEvent, type HttpInterceptorFn, type HttpRequest, HttpResponse } from '@angular/common/http';
import { type Observable, catchError, defer, delay, map, of, throwError } from 'rxjs';
import type { Me } from '../app/core/auth';
import type { ActivationGroup, JourneyAction, JourneyEvent, JourneyState, RevealedEmail, Role, SurveyOutcome, SurveySummary, TourSummary, User, UserActivity } from '../app/core/models';
import { DEV_PROFILES, chosenProfile, withDevProfile } from './dev-identity';
import { MockError, fail, getProject, missingRoute } from './project-mock';

const ME_ROUTE = '/api/me';
const USERS_ROUTE = /^\/api\/users\/?$/;
const ROLE_ROUTE = /^\/api\/users\/([^/]+)\/role\/?$/;
const REVEAL_ROUTE = /^\/api\/users\/([^/]+)\/reveal\/?$/;
const EVENTS_ROUTE = /^\/api\/journeys\/tour\/([^/]+)\/events\/?$/;
const SUMMARY_ROUTE = /^\/api\/journeys\/tour\/([^/]+)\/summary\/?$/;
const SURVEY_RESPONSES_ROUTE = /^\/api\/surveys\/([^/]+)\/responses\/?$/;
const SURVEY_SUMMARY_ROUTE = /^\/api\/surveys\/([^/]+)\/summary\/?$/;
const LIST_ROUTE = /^\/api\/(migrations|projects)\/?$/;
const OWN_ROUTES = [USERS_ROUTE, ROLE_ROUTE, REVEAL_ROUTE, EVENTS_ROUTE, SUMMARY_ROUTE, SURVEY_RESPONSES_ROUTE, SURVEY_SUMMARY_ROUTE];
const LATENCY_MS = 150;
const ROLES: readonly Role[] = ['admin', 'migrador', 'auditor'];
const ACTIONS: readonly JourneyAction[] = ['started', 'step', 'completed', 'skipped', 'replayed'];
const ACTIVATION_GROUPS: readonly ActivationGroup[] = ['completed', 'skipped', 'started', 'none'];
const TOUR_KEYS = ['principal'];
const SURVEY_KEYS = ['ces'];
const OUTCOMES: readonly SurveyOutcome[] = ['answered', 'dismissed'];
const SURVEY_MINIMUM = 5;
const SURVEY_COMMENTS = 20;
const ANONYMOUS: Me = { user: 'anonymous', role: 'migrador', authenticated: false };

interface Account extends Omit<User, 'self' | 'tour'> {
  activity: UserActivity;
}

interface Answer {
  score: number;
  comment: string | null;
  source: string;
  target: string;
  on: string;
}

const accounts = new Map<string, Account>();
const tours = new Map<string, JourneyState>();
const offers = new Map<string, SurveyOutcome>();
const answers: Answer[] = [];

function daysAgo(days: number): string {
  return new Date(Date.now() - days * 86_400_000).toISOString();
}

function day(days: number): string {
  return daysAgo(days).slice(0, 10);
}

function publicId(index: number): string {
  return `0b8f6d2e-4c1a-4e7b-9a3d-${(index + 1).toString(16).padStart(12, '0')}`;
}

function activity(migrations: number, projects: number, failed: number, days: number | null): UserActivity {
  return { migrations, projects, failed, lastActivityAt: days === null ? null : daysAgo(days) };
}

function visible(part: string): string {
  return [...part].slice(0, Math.max(0, Math.min(2, [...part].length - 1))).join('');
}

export function obfuscateEmail(email: string): string {
  const at = email.lastIndexOf('@');
  if (at < 0) return `${visible(email)}•••`;
  const domain = email.slice(at + 1);
  const dot = domain.lastIndexOf('.');
  const host = dot < 0 ? domain : domain.slice(0, dot);
  const tld = dot < 0 ? '' : domain.slice(dot);
  return `${visible(email.slice(0, at))}•••@${visible(host)}•••${tld}`;
}

export function resetIdentityMock(): void {
  accounts.clear();
  tours.clear();
  const seed: Omit<Account, 'id'>[] = [
    { email: 'plataforma@demo.local', displayName: 'Equipo de plataforma', role: 'admin', createdAt: daysAgo(90), lastSeenAt: daysAgo(3), pinned: true, activity: activity(3, 1, 0, 3) },
    ...DEV_PROFILES.map((profile, index) => ({
      email: profile.user,
      displayName: profile.displayName,
      role: profile.role,
      createdAt: daysAgo(60 - index * 10),
      lastSeenAt: daysAgo(index),
      pinned: profile.role === 'admin',
      activity: [activity(14, 2, 1, 0), activity(22, 4, 3, 1), activity(0, 0, 0, null)][index],
    })),
    { email: 'diana.castro@demo.local', displayName: 'Diana Castro', role: 'migrador', createdAt: daysAgo(20), lastSeenAt: daysAgo(2), pinned: false, activity: activity(9, 1, 0, 2) },
    { email: 'felipe.ortiz@demo.local', role: 'migrador', createdAt: daysAgo(12), pinned: false, activity: activity(2, 0, 2, 6) },
    { email: 'mateo.silva@demo.local', displayName: 'Mateo Silva', role: 'auditor', createdAt: daysAgo(5), lastSeenAt: daysAgo(1), pinned: false, activity: activity(0, 0, 0, null) },
  ];
  seed.forEach((account, index) => accounts.set(publicId(index), { id: publicId(index), ...account }));
  tours.set('plataforma@demo.local', { key: 'principal', version: 1, status: 'completed', step: 6 });
  tours.set('diana.castro@demo.local', { key: 'principal', version: 1, status: 'completed', step: 6 });
  tours.set('felipe.ortiz@demo.local', { key: 'principal', version: 1, status: 'skipped', step: 2 });
  tours.set('mateo.silva@demo.local', { key: 'principal', version: 1, status: 'started', step: 2 });
  offers.clear();
  offers.set('plataforma@demo.local', 'answered').set('diana.castro@demo.local', 'answered').set('felipe.ortiz@demo.local', 'dismissed');
  answers.length = 0;
  answers.push(
    { score: 6, comment: 'El ejemplo de la cooperativa me sirvió de guía.', source: 'cobol', target: 'java', on: day(9) },
    { score: 7, comment: null, source: 'cobol', target: 'java', on: day(6) },
    { score: 3, comment: 'Los COPY anidados no quedaron claros en el reporte.', source: 'cobol', target: 'java', on: day(4) },
    { score: 5, comment: null, source: 'cobol', target: 'java', on: day(2) },
  );
}

function byEmail(email: string | undefined): Account | undefined {
  return [...accounts.values()].find((account) => account.email === email);
}

function canReveal(email: string | undefined): boolean {
  const account = byEmail(email);
  return account?.role === 'admin' && account.pinned;
}

function toView(account: Account, viewer: string | undefined): User {
  const tour = tours.get(account.email);
  return {
    ...account,
    email: obfuscateEmail(account.email),
    self: account.email === viewer,
    tour: tour ? { status: tour.status, step: tour.step, version: tour.version } : null,
  };
}

function surveyDue(email: string): boolean {
  const role = byEmail(email)?.role;
  return (role === 'admin' || role === 'migrador') && !offers.has(email);
}

export function describeMe(me: Me): Me {
  return { ...me, revealEmails: canReveal(me.user), journeys: { tour: tours.get(me.user) ?? null }, surveys: { ces: { due: surveyDue(me.user) } } };
}

export function listUsers(q: string, limit: number, offset: number, viewer?: string): { items: User[]; total: number } {
  const term = q.trim().toLowerCase();
  const byEmailToo = canReveal(viewer);
  const matches = [...accounts.values()]
    .filter((account) => !term || (byEmailToo && account.email.includes(term)) || account.displayName?.toLowerCase().includes(term))
    .sort((a, b) => a.email.localeCompare(b.email));
  return { items: matches.slice(offset, offset + Math.min(Math.max(limit, 1), 200)).map((account) => toView(account, viewer)), total: matches.length };
}

export function changeRole(id: string, role: unknown, viewer?: string): User {
  const account = accounts.get(id);
  if (!account) throw new MockError(404, 'not_found', 'No existe el usuario');
  if (typeof role !== 'string' || !ROLES.includes(role as Role)) throw new MockError(400, 'validation_error', 'La solicitud no es valida', ['role: debe ser admin | migrador | auditor']);
  if (account.pinned) throw new MockError(409, 'admin_pinned', 'El administrador es fijo por configuracion');
  const admins = [...accounts.values()].filter((item) => item.role === 'admin' && !item.pinned);
  if (account.role === 'admin' && role !== 'admin' && admins.length === 1) throw new MockError(409, 'last_admin', 'No se puede quitar el ultimo administrador');
  const updated = { ...account, role: role as Role };
  accounts.set(id, updated);
  return toView(updated, viewer);
}

export function revealEmail(id: string, viewer: string | undefined): RevealedEmail {
  if (byEmail(viewer)?.role !== 'admin') throw new MockError(403, 'forbidden', 'Se requiere rol admin');
  if (!canReveal(viewer)) throw new MockError(403, 'reveal_forbidden', 'Solo el administrador fijado puede revelar correos');
  const account = accounts.get(id);
  if (!account) throw new MockError(404, 'not_found', 'No existe el usuario');
  return { id, email: account.email };
}

function validEvents(body: unknown): { version: number; events: JourneyEvent[] } {
  const { version, events } = (body ?? {}) as { version?: unknown; events?: unknown };
  const details: string[] = [];
  if (!Number.isInteger(version) || (version as number) < 1 || (version as number) > 999) details.push('version: debe estar entre 1 y 999');
  if (!Array.isArray(events) || events.length < 1 || events.length > 20) details.push('events: entre 1 y 20 eventos');
  else if (!events.every((event: Partial<JourneyEvent>) => Number.isInteger(event?.step) && event.step! >= 0 && event.step! <= 50 && ACTIONS.includes(event.action as JourneyAction))) {
    details.push('events: step entre 0 y 50 y action started | step | completed | skipped | replayed');
  }
  if (details.length) throw new MockError(400, 'validation_error', 'La solicitud no es valida', details);
  return { version: version as number, events: events as JourneyEvent[] };
}

function nextState(state: JourneyState | undefined, key: string, version: number, { step, action }: JourneyEvent): JourneyState | undefined {
  const current = state && state.version >= version ? state : undefined;
  switch (action) {
    case 'started':
      return current ?? { key, version, status: 'started', step };
    case 'step':
      return current?.status === 'started' ? { ...current, step: Math.max(current.step, step) } : state;
    case 'completed':
    case 'skipped':
      if (current && current.status !== 'started') return current;
      return { key, version, status: action, step: Math.max(current?.step ?? 0, step) };
    default:
      return state;
  }
}

export function recordTourEvents(key: string, body: unknown, viewer: string | undefined): void {
  if (!TOUR_KEYS.includes(key)) throw new MockError(404, 'not_found', 'No existe el recorrido');
  const { version, events } = validEvents(body);
  if (!viewer) return;
  for (const event of events) {
    const state = nextState(tours.get(viewer), key, version, event);
    if (state) tours.set(viewer, state);
  }
}

export function tourSummary(key: string, viewer: string | undefined): TourSummary {
  if (byEmail(viewer)?.role !== 'admin') throw new MockError(403, 'forbidden', 'Se requiere rol admin');
  if (!TOUR_KEYS.includes(key)) throw new MockError(404, 'not_found', 'No existe el recorrido');
  const states = [...tours.values()].filter((state) => state.key === key);
  const version = Math.max(1, ...states.map((state) => state.version));
  const current = states.filter((state) => state.version === version);
  const deepest = Math.max(-1, ...current.map((state) => state.step));
  const groups = new Map<ActivationGroup, { users: number; withSuccess: number }>(ACTIVATION_GROUPS.map((group) => [group, { users: 0, withSuccess: 0 }]));
  for (const account of accounts.values()) {
    const state = tours.get(account.email);
    const group = groups.get(state?.version === version ? state.status : 'none')!;
    group.users++;
    if (account.activity.migrations + account.activity.projects > account.activity.failed) group.withSuccess++;
  }
  return {
    key,
    version,
    users: accounts.size,
    started: current.length,
    completed: current.filter((state) => state.status === 'completed').length,
    skipped: current.filter((state) => state.status === 'skipped').length,
    steps: Array.from({ length: deepest + 1 }, (_, step) => ({ step, reached: current.filter((state) => state.step >= step).length })),
    activation: [...groups].map(([group, counts]) => ({ group, ...counts })),
  };
}

interface SurveyBody {
  version?: unknown;
  outcome?: unknown;
  score?: unknown;
  comment?: unknown;
  jobId?: unknown;
  projectId?: unknown;
}

function validAnswer(body: unknown): { outcome: SurveyOutcome; score: number | null; comment: string | null; jobId: string | null; projectId: string | null } {
  const { version, outcome, score, comment, jobId, projectId } = (body ?? {}) as SurveyBody;
  const details: string[] = [];
  if (version !== 1) details.push('version: debe ser 1');
  if (!OUTCOMES.includes(outcome as SurveyOutcome)) details.push('outcome: debe ser answered | dismissed');
  if (outcome === 'answered' && !(Number.isInteger(score) && (score as number) >= 1 && (score as number) <= 7)) details.push(score === undefined || score === null ? 'score: es obligatorio con answered' : 'score: entre 1 y 7');
  if (outcome === 'dismissed' && score !== undefined && score !== null) details.push('score: no va con dismissed');
  if (comment !== undefined && comment !== null && (typeof comment !== 'string' || comment.length > 500)) details.push('comment: hasta 500 caracteres');
  const job = typeof jobId === 'string' && jobId ? jobId : null;
  const project = typeof projectId === 'string' && projectId ? projectId : null;
  if (!job === !project) details.push('jobId, projectId: debe venir exactamente uno');
  if (details.length) throw new MockError(400, 'validation_error', 'La solicitud no es valida', details);
  const text = typeof comment === 'string' ? comment.trim() : '';
  return { outcome: outcome as SurveyOutcome, score: outcome === 'answered' ? (score as number) : null, comment: text || null, jobId: job, projectId: project };
}

function surveyPair(projectId: string | null): { source: string; target: string } {
  if (!projectId) return { source: 'cobol', target: 'java' };
  let project;
  try {
    project = getProject(projectId);
  } catch {
    throw new MockError(404, 'survey_target_not_found', 'No existe la migracion o no es tuya');
  }
  if (project.status !== 'done') throw new MockError(409, 'survey_target_not_done', 'La migracion no ha terminado');
  return { source: project.request.sourceLanguage, target: project.request.targetLanguage };
}

export function recordSurveyResponse(key: string, body: unknown, viewer: string | undefined): void {
  const role = byEmail(viewer)?.role;
  if (role !== 'admin' && role !== 'migrador') throw new MockError(403, 'forbidden', 'Se requiere rol migrador o admin');
  if (!SURVEY_KEYS.includes(key)) throw new MockError(404, 'not_found', 'No existe la encuesta');
  const answer = validAnswer(body);
  const pair = surveyPair(answer.projectId);
  if (!surveyDue(viewer!)) throw new MockError(409, 'survey_not_due', 'La encuesta no esta pendiente');
  offers.set(viewer!, answer.outcome);
  if (answer.outcome === 'answered') answers.push({ score: answer.score!, comment: answer.comment, ...pair, on: day(0) });
}

function average(scores: number[]): number {
  return Math.round((scores.reduce((sum, score) => sum + score, 0) / scores.length) * 10) / 10;
}

export function surveySummary(key: string, viewer: string | undefined): SurveySummary {
  if (byEmail(viewer)?.role !== 'admin') throw new MockError(403, 'forbidden', 'Se requiere rol admin');
  if (!SURVEY_KEYS.includes(key)) throw new MockError(404, 'not_found', 'No existe la encuesta');
  const responses = answers.length;
  const dismissals = [...offers.values()].filter((outcome) => outcome === 'dismissed').length;
  if (responses < SURVEY_MINIMUM) return { version: 1, responses, dismissed: dismissals, score: null, easy: null, distribution: null, pairs: [], comments: [] };
  const scores = answers.map((answer) => answer.score);
  const pairs = new Map<string, Answer[]>();
  for (const answer of answers) pairs.set(`${answer.source}-${answer.target}`, [...(pairs.get(`${answer.source}-${answer.target}`) ?? []), answer]);
  return {
    version: 1,
    responses,
    dismissed: dismissals,
    score: average(scores),
    easy: Math.round((scores.filter((score) => score >= 5).length / responses) * 100) / 100,
    distribution: Array.from({ length: 7 }, (_, index) => scores.filter((score) => score === index + 1).length),
    pairs: [...pairs.values()]
      .filter((group) => group.length >= SURVEY_MINIMUM)
      .sort((a, b) => b.length - a.length)
      .map((group) => ({ source: group[0].source, target: group[0].target, responses: group.length, score: average(group.map((answer) => answer.score)) })),
    comments: answers
      .filter((answer) => answer.comment)
      .slice(-SURVEY_COMMENTS)
      .reverse()
      .map((answer) => ({ on: answer.on, score: answer.score, text: answer.comment! })),
  };
}

function unsupported(error: unknown): boolean {
  if (missingRoute(error)) return true;
  if (!(error instanceof HttpErrorResponse)) return false;
  if (error.status === 401) return chosenProfile() !== null;
  return error.status === 403 && (error.error as { error?: unknown } | null)?.error !== 'forbidden';
}

function ok(request: HttpRequest<unknown>, body: unknown, status = 200, headers?: HttpHeaders): Observable<HttpEvent<unknown>> {
  return of(new HttpResponse({ status, url: request.url, body, headers }));
}

function respond(request: HttpRequest<unknown>, path: string): Observable<HttpEvent<unknown>> {
  if (path === ME_ROUTE) return ok(request, devMe(ANONYMOUS));
  const viewer = chosenProfile()?.user;
  const role = path.match(ROLE_ROUTE);
  if (role && request.method === 'PUT') return ok(request, changeRole(decodeURIComponent(role[1]), (request.body as { role?: unknown } | null)?.role, viewer));
  const reveal = path.match(REVEAL_ROUTE);
  if (reveal && request.method === 'POST') return ok(request, revealEmail(decodeURIComponent(reveal[1]), viewer));
  const events = path.match(EVENTS_ROUTE);
  if (events && request.method === 'POST') {
    recordTourEvents(decodeURIComponent(events[1]), request.body, viewer);
    return ok(request, null, 204);
  }
  const responses = path.match(SURVEY_RESPONSES_ROUTE);
  if (responses && request.method === 'POST') {
    recordSurveyResponse(decodeURIComponent(responses[1]), request.body, viewer);
    return ok(request, null, 204);
  }
  const survey = path.match(SURVEY_SUMMARY_ROUTE);
  if (survey) return ok(request, surveySummary(decodeURIComponent(survey[1]), viewer));
  const summary = path.match(SUMMARY_ROUTE);
  if (summary) return ok(request, tourSummary(decodeURIComponent(summary[1]), viewer));
  const limit = Number(request.params.get('limit') ?? 50) || 50;
  const offset = Number(request.params.get('offset') ?? 0) || 0;
  const { items, total } = listUsers(request.params.get('q') ?? '', limit, offset, viewer);
  return ok(request, items, 200, new HttpHeaders({ 'X-Total-Count': String(total) }));
}

function devMe(body: Me): Me {
  const me = withDevProfile(body);
  return me === body ? body : describeMe(me);
}

interface Owned {
  owner?: string;
  ownerName?: string;
  ownerSelf?: boolean;
}

export function withOwner<T extends object>(item: T & Owned, viewer: string | undefined): T & Owned {
  if (item.ownerSelf !== undefined) return item;
  const owner = item.owner ?? viewer ?? 'anonymous';
  const account = byEmail(owner);
  const self = owner === viewer;
  return { ...item, owner: account ? obfuscateEmail(owner) : owner, ownerName: account?.displayName, ownerSelf: self };
}

function withOwners(event: HttpEvent<unknown>): HttpEvent<unknown> {
  if (!(event instanceof HttpResponse) || !Array.isArray(event.body)) return event;
  const viewer = chosenProfile()?.user;
  return event.clone({ body: event.body.map((item: Owned) => withOwner(item, viewer)) });
}

resetIdentityMock();

export const identityMock: HttpInterceptorFn = (request, next) => {
  const path = request.url.split('?')[0];
  if (LIST_ROUTE.test(path) && request.params.get('scope') === 'all') return next(request).pipe(map(withOwners));
  if (path !== ME_ROUTE && !OWN_ROUTES.some((route) => route.test(path))) return next(request);
  return next(request).pipe(
    map((event) => (path === ME_ROUTE && event instanceof HttpResponse ? event.clone({ body: devMe(event.body as Me) }) : event)),
    catchError((error: unknown) =>
      unsupported(error)
        ? defer(() => respond(request, path)).pipe(
            delay(LATENCY_MS),
            catchError((failure: unknown) => fail(request, failure)),
          )
        : throwError(() => error),
    ),
  );
};
