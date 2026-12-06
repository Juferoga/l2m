import { HttpErrorResponse, HttpHeaders, type HttpEvent, type HttpInterceptorFn, type HttpRequest, HttpResponse } from '@angular/common/http';
import { type Observable, catchError, defer, delay, map, of, throwError } from 'rxjs';
import type { Me } from '../app/core/auth';
import type { Role, User } from '../app/core/models';
import { DEV_PROFILES, withDevProfile } from './dev-identity';
import { MockError, fail, missingRoute } from './project-mock';

const ME_ROUTE = '/api/me';
const USERS_ROUTE = /^\/api\/users\/?$/;
const ROLE_ROUTE = /^\/api\/users\/([^/]+)\/role\/?$/;
const LIST_ROUTE = /^\/api\/(migrations|projects)\/?$/;
const LATENCY_MS = 150;
const ROLES: readonly Role[] = ['admin', 'migrador', 'auditor'];
const ANONYMOUS: Me = { user: 'anonymous', role: 'migrador', authenticated: false };

const users = new Map<string, User>();

function daysAgo(days: number): string {
  return new Date(Date.now() - days * 86_400_000).toISOString();
}

export function resetIdentityMock(): void {
  users.clear();
  const seed: User[] = [
    { email: 'plataforma@demo.local', displayName: 'Equipo de plataforma', role: 'admin', createdAt: daysAgo(90), lastSeenAt: daysAgo(3), pinned: true },
    ...DEV_PROFILES.map((profile, index) => ({
      email: profile.user,
      displayName: profile.displayName,
      role: profile.role,
      createdAt: daysAgo(60 - index * 10),
      lastSeenAt: daysAgo(index),
      pinned: false,
    })),
    { email: 'diana.castro@demo.local', displayName: 'Diana Castro', role: 'migrador', createdAt: daysAgo(20), lastSeenAt: daysAgo(2), pinned: false },
    { email: 'felipe.ortiz@demo.local', role: 'migrador', createdAt: daysAgo(12), pinned: false },
    { email: 'mateo.silva@demo.local', displayName: 'Mateo Silva', role: 'auditor', createdAt: daysAgo(5), lastSeenAt: daysAgo(1), pinned: false },
  ];
  for (const user of seed) users.set(user.email, user);
}

export function listUsers(q: string, limit: number, offset: number): { items: User[]; total: number } {
  const term = q.trim().toLowerCase();
  const matches = [...users.values()]
    .filter((user) => !term || user.email.includes(term) || user.displayName?.toLowerCase().includes(term))
    .sort((a, b) => a.email.localeCompare(b.email));
  return { items: matches.slice(offset, offset + Math.min(Math.max(limit, 1), 200)), total: matches.length };
}

export function changeRole(email: string, role: unknown): User {
  const user = users.get(email);
  if (!user) throw new MockError(404, 'not_found', 'No existe el usuario');
  if (typeof role !== 'string' || !ROLES.includes(role as Role)) throw new MockError(400, 'validation_error', 'La solicitud no es valida', ['role: debe ser admin | migrador | auditor']);
  if (user.pinned) throw new MockError(409, 'admin_pinned', 'El administrador es fijo por configuracion');
  const admins = [...users.values()].filter((item) => item.role === 'admin' && !item.pinned);
  if (user.role === 'admin' && role !== 'admin' && admins.length === 1) throw new MockError(409, 'last_admin', 'No se puede quitar el ultimo administrador');
  const updated = { ...user, role: role as Role };
  users.set(email, updated);
  return updated;
}

function unsupported(error: unknown): boolean {
  if (missingRoute(error)) return true;
  if (!(error instanceof HttpErrorResponse) || error.status !== 403) return false;
  return (error.error as { error?: unknown } | null)?.error !== 'forbidden';
}

function respond(request: HttpRequest<unknown>, path: string): Observable<HttpEvent<unknown>> {
  if (path === ME_ROUTE) return of(new HttpResponse({ status: 200, url: request.url, body: withDevProfile(ANONYMOUS) }));
  const role = path.match(ROLE_ROUTE);
  if (role && request.method === 'PUT') {
    const body = request.body as { role?: unknown } | null;
    return of(new HttpResponse({ status: 200, url: request.url, body: changeRole(decodeURIComponent(role[1]), body?.role) }));
  }
  const limit = Number(request.params.get('limit') ?? 50) || 50;
  const offset = Number(request.params.get('offset') ?? 0) || 0;
  const { items, total } = listUsers(request.params.get('q') ?? '', limit, offset);
  return of(new HttpResponse({ status: 200, url: request.url, headers: new HttpHeaders({ 'X-Total-Count': String(total) }), body: items }));
}

function withOwners(event: HttpEvent<unknown>): HttpEvent<unknown> {
  if (!(event instanceof HttpResponse) || !Array.isArray(event.body)) return event;
  return event.clone({ body: event.body.map((item: { owner?: string }) => ({ owner: 'anonymous', ...item })) });
}

resetIdentityMock();

export const identityMock: HttpInterceptorFn = (request, next) => {
  const path = request.url.split('?')[0];
  if (LIST_ROUTE.test(path) && request.params.get('scope') === 'all') return next(request).pipe(map(withOwners));
  if (path !== ME_ROUTE && !USERS_ROUTE.test(path) && !ROLE_ROUTE.test(path)) return next(request);
  return next(request).pipe(
    map((event) => (path === ME_ROUTE && event instanceof HttpResponse ? event.clone({ body: withDevProfile(event.body as Me) }) : event)),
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
