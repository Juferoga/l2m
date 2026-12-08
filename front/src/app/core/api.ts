import { HttpClient, HttpErrorResponse, type HttpHeaders, type HttpResourceRef, type HttpResponse, httpResource } from '@angular/common/http';
import { Injectable, type Signal, computed, effect, inject, signal } from '@angular/core';
import { type Observable, catchError, from, map, retry, switchMap, throwError, timer } from 'rxjs';
import { backoffDelay } from './polling';
import type {
  Health,
  Job,
  JourneyEvents,
  JobStatus,
  MetricsSummary,
  MigrationRequest,
  ProjectJob,
  ProjectRequest,
  ProjectSample,
  Role,
  RevealedEmail,
  RuleCatalog,
  Sample,
  Scope,
  SurveyAnswer,
  SurveySummary,
  TargetLanguage,
  TourSummary,
  User,
} from './models';

export const API = {
  health: '/health',
  migrations: '/api/migrations',
  projects: '/api/projects',
  rules: '/api/rules',
  samples: '/api/samples',
  projectSamples: '/api/samples/projects',
  summary: '/api/metrics/summary',
  telemetry: '/api/telemetry',
  me: '/api/me',
  users: '/api/users',
  journeys: '/api/journeys',
  surveys: '/api/surveys',
} as const;

export const HISTORY_LIMIT = 200;
export const IDEMPOTENCY_HEADER = 'Idempotency-Key';
export const IN_PROGRESS_RETRIES = 3;
export const TOTAL_COUNT_HEADER = 'X-Total-Count';

export interface Page {
  index: number;
  size: number;
}

export interface PagedList<T> {
  resource: HttpResourceRef<T[]>;
  server: Signal<boolean>;
  total: Signal<number>;
}

export interface Download {
  blob: Blob;
  fileName: string;
}

export function newIdempotencyKey(): string {
  if (typeof crypto.randomUUID === 'function') return crypto.randomUUID();
  return Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, '0')).join('');
}

function isInProgress(error: unknown): boolean {
  return error instanceof HttpErrorResponse && error.status === 409 && (error.error as { error?: unknown } | null)?.error === 'idempotency_in_progress';
}

function retryInProgress<T>(): (source: Observable<T>) => Observable<T> {
  return retry({
    count: IN_PROGRESS_RETRIES,
    delay: (error, attempt) => (isInProgress(error) ? timer(backoffDelay(attempt)) : throwError(() => error)),
  });
}

export function projectForm(request: ProjectRequest): FormData {
  const form = new FormData();
  form.append('sourceLanguage', request.sourceLanguage);
  form.append('targetLanguage', request.targetLanguage);
  const name = request.projectName?.trim();
  if (name) form.append('projectName', name);
  if (request.sampleId) form.append('sampleId', request.sampleId);
  else if (request.file) form.append('file', request.file, request.file.name);
  form.append('display', request.display);
  return form;
}

export function attachmentName(header: string | null, fallback: string): string {
  const match = header?.match(/filename\*?=(?:UTF-8'')?"?([^";]+)"?/i);
  return match ? decodeURIComponent(match[1].trim()) : fallback;
}

function readBlobError(error: unknown): Observable<never> {
  if (!(error instanceof HttpErrorResponse) || !(error.error instanceof Blob)) return throwError(() => error);
  return from(error.error.text()).pipe(
    switchMap((text) => {
      let body: unknown = null;
      try {
        body = JSON.parse(text);
      } catch {
        body = null;
      }
      return throwError(() => new HttpErrorResponse({ error: body, headers: error.headers, status: error.status, statusText: error.statusText, url: error.url ?? undefined }));
    }),
  );
}

export function totalCount(headers: HttpHeaders | undefined): number | null {
  const value = headers?.get(TOTAL_COUNT_HEADER);
  return value && /^\d+$/.test(value) ? Number(value) : null;
}

function scopeParams(scope: string | undefined): Record<string, string> {
  return scope === 'all' ? { scope } : {};
}

function listParams(status: JobStatus | null, scope: Scope, limit: number, offset?: number): Record<string, string | number> {
  const params: Record<string, string | number> = offset === undefined ? { limit } : { limit, offset };
  if (status) params['status'] = status;
  if (scope === 'all') params['scope'] = scope;
  return params;
}

@Injectable({ providedIn: 'root' })
export class Api {
  private readonly http = inject(HttpClient);
  private readonly serverPaged = signal<readonly string[]>([]);

  create(request: MigrationRequest, key: string): Observable<Job> {
    return this.http.post<Job>(API.migrations, request, { headers: { [IDEMPOTENCY_HEADER]: key } }).pipe(retryInProgress());
  }

  get(id: string): Observable<Job> {
    return this.http.get<Job>(`${API.migrations}/${encodeURIComponent(id)}`);
  }

  createProject(request: ProjectRequest, key: string): Observable<ProjectJob> {
    return this.http.post<ProjectJob>(API.projects, projectForm(request), { headers: { [IDEMPOTENCY_HEADER]: key } }).pipe(retryInProgress());
  }

  remigrateProject(id: string, targetLanguage: TargetLanguage, key: string, scope?: string): Observable<ProjectJob> {
    return this.http
      .post<ProjectJob>(`${API.projects}/${encodeURIComponent(id)}/remigrate`, { targetLanguage }, { params: scopeParams(scope), headers: { [IDEMPOTENCY_HEADER]: key } })
      .pipe(retryInProgress());
  }

  getProject(id: string): Observable<ProjectJob> {
    return this.http.get<ProjectJob>(`${API.projects}/${encodeURIComponent(id)}`);
  }

  downloadProject(id: string, fallback = 'proyecto.zip', scope?: string): Observable<Download> {
    return this.downloadZip(`${API.projects}/${encodeURIComponent(id)}/download`, fallback, scopeParams(scope));
  }

  downloadProjectSample(id: string): Observable<Download> {
    return this.downloadZip(`${API.projectSamples}/${encodeURIComponent(id)}/zip`, `${id}.zip`);
  }

  private downloadZip(url: string, fallback: string, params: Record<string, string> = {}): Observable<Download> {
    return this.http.get(url, { params, observe: 'response', responseType: 'blob' }).pipe(
      map((response: HttpResponse<Blob>) => ({
        blob: response.body ?? new Blob([], { type: 'application/zip' }),
        fileName: attachmentName(response.headers.get('Content-Disposition'), fallback),
      })),
      catchError(readBlobError),
    );
  }

  health() {
    return httpResource<Health>(() => API.health);
  }

  samples() {
    return httpResource<Sample[]>(() => API.samples, { defaultValue: [] });
  }

  projectSamples() {
    return httpResource<ProjectSample[]>(() => API.projectSamples, { defaultValue: [] });
  }

  rules() {
    return httpResource<RuleCatalog>(() => API.rules);
  }

  summary() {
    return httpResource<MetricsSummary>(() => API.summary);
  }

  jobs(status: () => JobStatus | null, page: () => Page, scope: () => Scope = () => 'mine') {
    return this.list<Job>(API.migrations, status, page, scope);
  }

  job(id: () => string | undefined, scope: () => string | undefined = () => undefined) {
    return httpResource<Job>(() => {
      const value = id();
      return value ? { url: `${API.migrations}/${encodeURIComponent(value)}`, params: scopeParams(scope()) } : undefined;
    });
  }

  projects(status: () => JobStatus | null, page: () => Page, scope: () => Scope = () => 'mine') {
    return this.list<ProjectJob>(API.projects, status, page, scope);
  }

  project(id: () => string | undefined, scope: () => string | undefined = () => undefined) {
    return httpResource<ProjectJob>(() => {
      const value = id();
      return value ? { url: `${API.projects}/${encodeURIComponent(value)}`, params: scopeParams(scope()) } : undefined;
    });
  }

  users(query: () => string, page: () => Page) {
    const total = signal(0);
    const resource = httpResource<User[]>(
      () => {
        const { index, size } = page();
        const params: Record<string, string | number> = { limit: size, offset: index * size };
        const q = query().trim();
        if (q) params['q'] = q;
        return { url: API.users, params };
      },
      { defaultValue: [] },
    );
    effect(() => {
      const count = totalCount(resource.headers());
      if (count !== null) total.set(count);
    });
    return { resource, total: total.asReadonly() };
  }

  setRole(id: string, role: Role): Observable<User | null> {
    return this.http.put<User | null>(`${API.users}/${encodeURIComponent(id)}/role`, { role });
  }

  revealEmail(id: string): Observable<RevealedEmail> {
    return this.http.post<RevealedEmail>(`${API.users}/${encodeURIComponent(id)}/reveal`, null);
  }

  tourEvents(key: string, body: JourneyEvents): Observable<void> {
    return this.http.post<void>(`${API.journeys}/tour/${encodeURIComponent(key)}/events`, body);
  }

  tourSummary(key: string) {
    return httpResource<TourSummary>(() => `${API.journeys}/tour/${encodeURIComponent(key)}/summary`);
  }

  surveyResponse(key: string, body: SurveyAnswer): Observable<void> {
    return this.http.post<void>(`${API.surveys}/${encodeURIComponent(key)}/responses`, body);
  }

  surveySummary(key: string) {
    return httpResource<SurveySummary>(() => `${API.surveys}/${encodeURIComponent(key)}/summary`);
  }

  private list<T>(url: string, status: () => JobStatus | null, page: () => Page, scope: () => Scope): PagedList<T> {
    const server = computed(() => this.serverPaged().includes(url));
    const total = signal(0);
    const resource = httpResource<T[]>(
      () => {
        if (!server()) return { url, params: listParams(status(), scope(), HISTORY_LIMIT) };
        const { index, size } = page();
        return { url, params: listParams(status(), scope(), size, index * size) };
      },
      { defaultValue: [] },
    );
    effect(() => {
      const count = totalCount(resource.headers());
      if (count === null) return;
      total.set(count);
      this.serverPaged.update((urls) => (urls.includes(url) ? urls : [...urls, url]));
    });
    return { resource, server, total: total.asReadonly() };
  }
}
