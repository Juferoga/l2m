import { HttpErrorResponse, type HttpEvent, HttpHeaders, type HttpInterceptorFn, type HttpRequest, HttpResponse } from '@angular/common/http';
import { type Observable, catchError, defer, delay, from, map, of, tap, throwError } from 'rxjs';
import {
  DISPLAY_MODES,
  type DisplayMode,
  type JobEvent,
  type JobStatus,
  type MetricsSummary,
  type Phase,
  type ProjectJob,
  SOURCE_EXTENSIONS,
  SOURCE_LANGUAGES,
  type SourceLanguage,
  TARGET_LANGUAGES,
  type TargetLanguage,
} from '../app/core/models';
import { MAX_ZIP_BYTES, PROJECT_NAME_PATTERN } from '../app/core/validation';
import { type Migration, migrateProject } from './project-engine';
import { PROJECT_SAMPLES } from './project-samples';
import { readZip, writeZip } from './zip';

const PROJECT_ROUTE = /^\/api\/projects(?:\/([^/]+))?(\/download|\/remigrate)?\/?$/;
const SAMPLES_ROUTE = '/api/samples/projects';
const SAMPLE_ZIP_ROUTE = /^\/api\/samples\/projects\/([^/]+)\/zip$/;
const SUMMARY_ROUTE = '/api/metrics/summary';
const QUEUED_MS = 600;
const RUNNING_MS = 2200;
const LATENCY_MS = 120;
const PHASES: Phase[] = ['lex', 'parse', 'transform', 'generate', 'report'];

interface Stored {
  id: string;
  created: number;
  source: SourceLanguage;
  target: TargetLanguage;
  name: string;
  display: DisplayMode;
  files: number;
  lines: number;
  sources: { path: string; content: string }[];
  outcome: Migration | { error: string };
}

export class MockError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    readonly details: string[] = [],
  ) {
    super(message);
  }
}

const store = new Map<string, Stored>();
let live = false;

function hex(length: number): string {
  return Array.from(crypto.getRandomValues(new Uint8Array(length / 2)), (byte) => byte.toString(16).padStart(2, '0')).join('');
}

function newId(at: number): string {
  return `P${new Date(at).toISOString().slice(0, 10).replaceAll('-', '')}-${hex(16)}`;
}

function iso(at: number): string {
  return new Date(at).toISOString();
}

function statusAt(item: Stored, now: number): JobStatus {
  const elapsed = now - item.created;
  if (elapsed < QUEUED_MS) return 'queued';
  if (elapsed < RUNNING_MS) return 'running';
  return 'error' in item.outcome ? 'failed' : 'done';
}

function events(item: Stored, now: number): JobEvent[] {
  const list: JobEvent[] = [{ jobId: item.id, ts: iso(item.created), phase: null, level: 'info', message: `Proyecto recibido: ${item.files} archivos`, durationMs: null }];
  if (now - item.created < QUEUED_MS) return list;
  list.push({ jobId: item.id, ts: iso(item.created + QUEUED_MS), phase: null, level: 'info', message: 'Proyecto tomado por un worker', durationMs: null });
  const step = (RUNNING_MS - QUEUED_MS) / (PHASES.length + 1);
  PHASES.forEach((phase, index) => {
    const at = item.created + QUEUED_MS + step * (index + 1);
    if (at <= now && !('error' in item.outcome && index > 2)) {
      list.push({ jobId: item.id, ts: iso(at), phase, level: 'info', message: `Fase ${phase} completada`, durationMs: Math.round(2 + index * 3) });
    }
  });
  if (now - item.created >= RUNNING_MS) {
    const failed = 'error' in item.outcome;
    list.push({
      jobId: item.id,
      ts: iso(item.created + RUNNING_MS),
      phase: null,
      level: failed ? 'error' : 'info',
      message: failed ? `El proyecto falló: ${'error' in item.outcome ? item.outcome.error : ''}` : 'Proyecto migrado',
      durationMs: null,
    });
  }
  return list;
}

function view(item: Stored, now: number, detail: boolean): ProjectJob {
  const status = statusAt(item, now);
  const done = status === 'done' && 'result' in item.outcome;
  const terminal = status === 'done' || status === 'failed';
  const job: ProjectJob = {
    id: item.id,
    createdAt: iso(item.created),
    updatedAt: iso(Math.min(now, item.created + RUNNING_MS)),
    status,
    request: { sourceLanguage: item.source, targetLanguage: item.target, projectName: item.name, files: item.files, lines: item.lines, display: item.display },
    metrics: done && 'metrics' in item.outcome ? item.outcome.metrics : { files: item.files, linesIn: item.lines },
    cacheHit: false,
  };
  if (status !== 'queued') job.startedAt = iso(item.created + QUEUED_MS);
  if (terminal) job.finishedAt = iso(item.created + RUNNING_MS);
  if (status === 'failed' && 'error' in item.outcome) job.error = item.outcome.error;
  if (detail && done && 'result' in item.outcome) job.result = item.outcome.result;
  if (detail) job.events = events(item, now);
  return job;
}

function deriveName(fileName: string): string {
  const base = fileName.slice(fileName.lastIndexOf('/') + 1).replace(/\.[^.]+$/, '');
  const clean = base
    .replace(/[^A-Za-z0-9._-]+/g, '-')
    .replace(/-{2,}/g, '-')
    .replace(/^[.-]+|[.-]+$/g, '')
    .slice(0, 60);
  return clean || 'proyecto';
}

function save(files: { path: string; content: string }[], source: SourceLanguage, target: TargetLanguage, name: string, display: DisplayMode = 'logger', created = Date.now(), error?: string): Stored {
  const outcome = error ? { error } : migrateProject(files, source, target, name);
  const accepted = 'result' in outcome ? outcome.metrics.files : files.length;
  const item: Stored = {
    id: newId(created),
    created,
    source,
    target,
    name,
    display,
    files: accepted,
    lines: files.reduce((sum, file) => sum + file.content.split('\n').length, 0),
    sources: files,
    outcome,
  };
  store.set(item.id, item);
  return item;
}

function seed(): void {
  const [cooperativa, facturacion] = PROJECT_SAMPLES;
  const now = Date.now();
  save(facturacion.files, 'delphi', 'python', facturacion.id, 'stdout', now - 26 * 3600_000);
  save(cooperativa.files, 'cobol', 'go', 'nomina-cooperativa', 'logger', now - 5 * 3600_000, 'timeout');
  save(cooperativa.files, 'cobol', 'java', cooperativa.id, 'logger', now - 2 * 3600_000);
}

export function resetProjectMock(): void {
  store.clear();
  live = false;
  seed();
}

function field(form: FormData, name: string): string | null {
  const value = form.get(name);
  return typeof value === 'string' && value.trim() ? value.trim() : null;
}

export async function createFromForm(form: FormData): Promise<ProjectJob> {
  const source = field(form, 'sourceLanguage');
  const target = field(form, 'targetLanguage');
  const name = field(form, 'projectName');
  const sampleId = field(form, 'sampleId');
  const file = form.get('file');
  const display = field(form, 'display') ?? 'logger';
  if (!DISPLAY_MODES.some((option) => option.value === display)) {
    throw new MockError(400, 'invalid_display', 'La salida de DISPLAY no es valida', ['display: debe ser logger | stdout']);
  }
  const mode = display as DisplayMode;
  const details: string[] = [];
  if (!SOURCE_LANGUAGES.some((option) => option.value === source)) details.push('sourceLanguage: debe ser cobol | delphi');
  if (!TARGET_LANGUAGES.some((option) => option.value === target)) details.push('targetLanguage: debe ser java | node | python | go | rust');
  if (name && !PROJECT_NAME_PATTERN.test(name)) details.push('projectName: de 1 a 60 caracteres, solo letras, numeros, punto, guion y guion bajo');
  const hasFile = file instanceof Blob;
  if (!hasFile && !sampleId) details.push('file: es obligatorio (o sampleId)');
  else if (hasFile && form.has('sampleId')) details.push('file y sampleId: envia solo uno de los dos');
  if (details.length) throw new MockError(400, 'validation_error', 'La solicitud no es valida', details);
  const language = source as SourceLanguage;
  const destination = target as TargetLanguage;
  if (sampleId) {
    const sample = PROJECT_SAMPLES.find((item) => item.id === sampleId);
    if (!sample) throw new MockError(400, 'sample_not_found', 'El ejemplo no existe', ['sampleId: no hay un proyecto de ejemplo con ese id']);
    if (sample.sourceLanguage !== language) {
      throw new MockError(400, 'validation_error', 'La solicitud no es valida', [`sampleId: el ejemplo es de ${sample.sourceLanguage}, no de ${language}`]);
    }
    return view(save(sample.files, language, destination, name ?? sample.id, mode), Date.now(), false);
  }
  const archive = file as File;
  if (archive.size > MAX_ZIP_BYTES) throw new MockError(413, 'zip_too_large', 'El zip supera 5 MiB');
  let entries: { path: string; content: string }[];
  try {
    entries = await readZip(await archive.arrayBuffer());
  } catch {
    throw new MockError(400, 'zip_invalid', 'El archivo no es un zip valido');
  }
  if (!entries.some((entry) => SOURCE_EXTENSIONS[language].some((ext) => entry.path.toLowerCase().endsWith(ext)))) throw new MockError(400, 'zip_empty', 'El zip no contiene archivos fuente', [`No hay archivos ${language} en el zip`]);
  return view(save(entries, language, destination, name ?? deriveName(archive.name ?? ''), mode), Date.now(), false);
}

export function remigrate(id: string, body: unknown): ProjectJob {
  const item = store.get(id);
  if (!item) throw new MockError(404, 'not_found', 'No existe el proyecto');
  const target = (body as { targetLanguage?: unknown } | null)?.targetLanguage;
  if (!TARGET_LANGUAGES.some((option) => option.value === target)) {
    throw new MockError(400, 'validation_error', 'La solicitud no es valida', ['targetLanguage: debe ser java | node | python | go | rust']);
  }
  if (target === item.target) throw new MockError(400, 'validation_error', 'La solicitud no es valida', [`targetLanguage: el proyecto ya esta en ${item.target}; elige otro destino`]);
  return view(save(item.sources, item.source, target as TargetLanguage, item.name, item.display), Date.now(), false);
}

function filteredProjects(status: string | null): ProjectJob[] {
  const now = Date.now();
  return [...store.values()]
    .sort((a, b) => b.created - a.created || (a.id < b.id ? -1 : 1))
    .map((item) => view(item, now, false))
    .filter((job) => !status || job.status === status);
}

export function listProjects(status: string | null, limit: number, offset = 0): ProjectJob[] {
  return filteredProjects(status).slice(offset, offset + Math.min(Math.max(limit, 1), 200));
}

export function getProject(id: string): ProjectJob {
  const item = store.get(id);
  if (!item) throw new MockError(404, 'not_found', 'No existe el proyecto');
  return view(item, Date.now(), true);
}

export function downloadProject(id: string): { blob: Blob; fileName: string } {
  const item = store.get(id);
  if (!item) throw new MockError(404, 'not_found', 'No existe el proyecto');
  const status = statusAt(item, Date.now());
  if (status !== 'done' || !('result' in item.outcome)) throw new MockError(409, 'conflict', `El proyecto no esta terminado (estado ${status})`);
  const entries = item.outcome.result.files.map((file) => ({ path: file.path, content: file.content ?? '' }));
  return { blob: new Blob([writeZip(entries)], { type: 'application/zip' }), fileName: `${item.name}-${item.target}.zip` };
}

export function downloadSample(id: string): { blob: Blob; fileName: string } {
  const sample = PROJECT_SAMPLES.find((option) => option.id === id);
  if (!sample || sample.origen) throw new MockError(404, 'sample_not_downloadable', 'El ejemplo no existe o no se puede descargar');
  const readme = `${sample.title}\n\nProyecto de ejemplo de Legacy2Modern (${id}). Súbelo en Migrar proyecto.\n`;
  return { blob: new Blob([writeZip([{ path: 'README.txt', content: readme }, ...sample.files])], { type: 'application/zip' }), fileName: `${id}.zip` };
}

export function fail(request: HttpRequest<unknown>, error: unknown): Observable<never> {
  const known = error instanceof MockError ? error : new MockError(500, 'internal', 'Error del simulador');
  return throwError(
    () =>
      new HttpErrorResponse({
        status: known.status,
        statusText: 'Mock',
        url: request.urlWithParams,
        error: { error: known.code, message: known.message, details: known.details },
      }),
  );
}

function respond(request: HttpRequest<unknown>, id: string | undefined, action: string | undefined): Observable<HttpEvent<unknown>> {
  const path = request.url.split('?')[0];
  if (path === SAMPLES_ROUTE) return of(new HttpResponse({ status: 200, url: request.url, body: PROJECT_SAMPLES }));
  const sampleZip = path.match(SAMPLE_ZIP_ROUTE);
  if (sampleZip) {
    const { blob, fileName } = downloadSample(decodeURIComponent(sampleZip[1]));
    const headers = new HttpHeaders({ 'Content-Type': 'application/zip', 'Content-Disposition': `attachment; filename="${fileName}"`, 'Cache-Control': 'private, max-age=3600' });
    return of(new HttpResponse({ status: 200, url: request.url, headers, body: blob }));
  }
  if (request.method === 'POST' && !id) {
    return from(createFromForm(request.body as FormData)).pipe(map((job) => new HttpResponse({ status: 202, url: request.url, body: job })));
  }
  if (request.method === 'POST' && id && action === '/remigrate') {
    return of(new HttpResponse({ status: 202, url: request.url, body: remigrate(decodeURIComponent(id), request.body) }));
  }
  if (!id) {
    const limit = Number(request.params.get('limit') ?? 50) || 50;
    const offset = Number(request.params.get('offset') ?? 0);
    if (!Number.isInteger(offset) || offset < 0) throw new MockError(400, 'validation_error', 'La solicitud no es valida', ['offset: debe ser un entero mayor o igual a 0']);
    const status = request.params.get('status');
    const headers = new HttpHeaders({ 'X-Total-Count': String(filteredProjects(status).length) });
    return of(new HttpResponse({ status: 200, url: request.url, headers, body: listProjects(status, limit, offset) }));
  }
  if (action === '/download') {
    const { blob, fileName } = downloadProject(decodeURIComponent(id));
    const headers = new HttpHeaders({ 'Content-Type': 'application/zip', 'Content-Disposition': `attachment; filename="${fileName}"` });
    return of(new HttpResponse({ status: 200, url: request.url, headers, body: blob }));
  }
  return of(new HttpResponse({ status: 200, url: request.url, body: getProject(decodeURIComponent(id)) }));
}

function mock(request: HttpRequest<unknown>, id: string | undefined, action: string | undefined): Observable<HttpEvent<unknown>> {
  return defer(() => respond(request, id, action)).pipe(
    delay(LATENCY_MS),
    catchError((error: unknown) => fail(request, error)),
  );
}

function withProjects(body: MetricsSummary | null): MetricsSummary | null {
  if (!body?.totals || body.totals.projects !== undefined || !store.size) return body;
  const jobs = listProjects(null, 200);
  const byTargetProjects: Record<string, number> = {};
  for (const job of jobs) byTargetProjects[job.request.targetLanguage] = (byTargetProjects[job.request.targetLanguage] ?? 0) + 1;
  return {
    ...body,
    totals: {
      ...body.totals,
      projects: jobs.length,
      projectsDone: jobs.filter((job) => job.status === 'done').length,
      projectsFailed: jobs.filter((job) => job.status === 'failed').length,
    },
    byTargetProjects,
  };
}

export function missingRoute(error: unknown): boolean {
  if (!(error instanceof HttpErrorResponse) || error.status !== 404) return false;
  const body = error.error as { error?: unknown } | null;
  return body?.error !== 'not_found' && body?.error !== 'sample_not_downloadable';
}

seed();

export const projectMock: HttpInterceptorFn = (request, next) => {
  const path = request.url.split('?')[0];
  if (path === SUMMARY_ROUTE) {
    return next(request).pipe(map((event) => (!live && event instanceof HttpResponse ? event.clone({ body: withProjects(event.body as MetricsSummary) }) : event)));
  }
  const match = path.match(PROJECT_ROUTE);
  if (!match && path !== SAMPLES_ROUTE && !SAMPLE_ZIP_ROUTE.test(path)) return next(request);
  if (live) return next(request);
  return next(request).pipe(
    tap((event) => {
      if (event instanceof HttpResponse) live = true;
    }),
    catchError((error: unknown) => (missingRoute(error) ? mock(request, match?.[1], match?.[2]) : throwError(() => error))),
  );
};
