import { HttpHeaders, provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { ApplicationRef, Injector, runInInjectionContext, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { API, Api, HISTORY_LIMIT, IDEMPOTENCY_HEADER, IN_PROGRESS_RETRIES, attachmentName, newIdempotencyKey, projectForm, totalCount } from './api';
import { describeError } from './errors';
import type { JobStatus } from './models';
import { makeJob, makeProject } from './testing';

describe('Api', () => {
  let api: Api;
  let http: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
    api = TestBed.inject(Api);
    http = TestBed.inject(HttpTestingController);
  });

  afterEach(() => http.verify());

  it('posts a migration request', () => {
    let id = '';
    api.create({ sourceLanguage: 'delphi', targetLanguage: 'go', code: 'begin end.', display: 'logger' }, 'key-1').subscribe((job) => (id = job.id));
    const request = http.expectOne(API.migrations);
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ sourceLanguage: 'delphi', targetLanguage: 'go', code: 'begin end.', display: 'logger' });
    request.flush(makeJob({}, 'queued'), { status: 202, statusText: 'Accepted' });
    expect(id).toBe('20261204-1a2b3c4d5e6f7a8b');
  });

  it('sends the idempotency key on both creations', () => {
    const zip = new File(['PK'], 'coop.zip', { type: 'application/zip' });
    api.create({ sourceLanguage: 'cobol', targetLanguage: 'java', code: 'x', display: 'logger' }, 'file-key').subscribe();
    const migration = http.expectOne(API.migrations);
    expect(migration.request.headers.get(IDEMPOTENCY_HEADER)).toBe('file-key');
    migration.flush(makeJob({}, 'queued'), { status: 202, statusText: 'Accepted' });

    api.createProject({ sourceLanguage: 'cobol', targetLanguage: 'java', file: zip, display: 'logger' }, 'project-key').subscribe();
    const project = http.expectOne(API.projects);
    expect(project.request.headers.get(IDEMPOTENCY_HEADER)).toBe('project-key');
    project.flush(makeProject({}, 'queued'), { status: 202, statusText: 'Accepted' });
  });

  it('remigrates a project with the new target, its key and the scope only when asked', () => {
    let id = '';
    api.remigrateProject('P20261205-1a2b3c4d5e6f7a8b', 'node', 'again-key').subscribe((job) => (id = job.id));
    const mine = http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/remigrate');
    expect(mine.request.method).toBe('POST');
    expect(mine.request.body).toEqual({ targetLanguage: 'node' });
    expect(mine.request.headers.get(IDEMPOTENCY_HEADER)).toBe('again-key');
    mine.flush(makeProject({ id: 'P20261205-9c8b7a6d5e4f3a2b' }, 'queued'), { status: 202, statusText: 'Accepted' });
    expect(id).toBe('P20261205-9c8b7a6d5e4f3a2b');

    api.remigrateProject('P20261205-1a2b3c4d5e6f7a8b', 'go', 'other-key', 'all').subscribe();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/remigrate?scope=all').flush(makeProject({}, 'queued'), { status: 202, statusText: 'Accepted' });
  });

  it('treats a replayed 202 like a new one', () => {
    let status = '';
    api.create({ sourceLanguage: 'cobol', targetLanguage: 'java', code: 'x', display: 'logger' }, 'file-key').subscribe((job) => (status = job.status));
    http.expectOne(API.migrations).flush(makeJob({}, 'running'), { status: 202, statusText: 'Accepted', headers: { 'Idempotent-Replayed': 'true' } });
    expect(status).toBe('running');
  });

  describe('while the same submission is still being processed', () => {
    const inProgress = { error: 'idempotency_in_progress', message: 'en proceso', details: [] };

    beforeEach(() => vi.useFakeTimers());
    afterEach(() => vi.useRealTimers());

    it('retries with the same key and returns the job once it is accepted', async () => {
      let id = '';
      api.create({ sourceLanguage: 'cobol', targetLanguage: 'java', code: 'x', display: 'logger' }, 'same-key').subscribe((job) => (id = job.id));
      http.expectOne(API.migrations).flush(inProgress, { status: 409, statusText: 'Conflict' });
      await vi.advanceTimersByTimeAsync(5000);
      const retry = http.expectOne(API.migrations);
      expect(retry.request.headers.get(IDEMPOTENCY_HEADER)).toBe('same-key');
      retry.flush(makeJob({}, 'queued'), { status: 202, statusText: 'Accepted', headers: { 'Idempotent-Replayed': 'true' } });
      expect(id).toBe('20261204-1a2b3c4d5e6f7a8b');
    });

    it('reuses the key on every project retry and gives up after a few', async () => {
      const zip = new File(['PK'], 'coop.zip', { type: 'application/zip' });
      let failure: unknown;
      api.createProject({ sourceLanguage: 'cobol', targetLanguage: 'java', file: zip, display: 'logger' }, 'project-key').subscribe({ error: (error) => (failure = error) });
      for (let attempt = 0; attempt <= IN_PROGRESS_RETRIES; attempt++) {
        const request = http.expectOne(API.projects);
        expect(request.request.headers.get(IDEMPOTENCY_HEADER)).toBe('project-key');
        request.flush(inProgress, { status: 409, statusText: 'Conflict' });
        await vi.advanceTimersByTimeAsync(5000);
      }
      expect(describeError(failure).message).toContain('Intenta de nuevo');
    });

    it('does not retry other errors', async () => {
      let failure: unknown;
      api.create({ sourceLanguage: 'cobol', targetLanguage: 'java', code: 'x', display: 'logger' }, 'same-key').subscribe({ error: (error) => (failure = error) });
      http.expectOne(API.migrations).flush({ error: 'idempotency_key_reused', message: 'otra', details: [] }, { status: 422, statusText: 'Unprocessable Entity' });
      await vi.advanceTimersByTimeAsync(5000);
      expect(describeError(failure).kind).toBe('conflict');
    });
  });

  it('builds keys the API accepts, with or without randomUUID', () => {
    const accepted = /^[A-Za-z0-9._:-]{1,128}$/;
    expect(newIdempotencyKey()).toMatch(accepted);
    vi.stubGlobal('crypto', { getRandomValues: crypto.getRandomValues.bind(crypto) });
    try {
      const first = newIdempotencyKey();
      expect(first).toMatch(accepted);
      expect(newIdempotencyKey()).not.toBe(first);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('reads one job', () => {
    api.get('20261204-1a2b3c4d5e6f7a8b').subscribe();
    http.expectOne('/api/migrations/20261204-1a2b3c4d5e6f7a8b').flush(makeJob());
  });

  it('lists jobs with the status filter', async () => {
    const status = signal<JobStatus | null>(null);
    const page = signal({ index: 0, size: 20 });
    const jobs = runInInjectionContext(TestBed.inject(Injector), () => api.jobs(status, page));
    TestBed.tick();
    http.expectOne(`${API.migrations}?limit=${HISTORY_LIMIT}`).flush([makeJob()]);
    await TestBed.inject(ApplicationRef).whenStable();
    expect(jobs.resource.value().length).toBe(1);
    expect(jobs.server()).toBe(false);

    status.set('failed');
    TestBed.tick();
    http.expectOne(`${API.migrations}?limit=${HISTORY_LIMIT}&status=failed`).flush([]);
    await TestBed.inject(ApplicationRef).whenStable();
    expect(jobs.resource.value()).toEqual([]);
  });

  it('switches to limit and offset once the API reports a total', async () => {
    const status = signal<JobStatus | null>(null);
    const page = signal({ index: 0, size: 20 });
    const jobs = runInInjectionContext(TestBed.inject(Injector), () => api.jobs(status, page));
    TestBed.tick();
    http.expectOne(`${API.migrations}?limit=${HISTORY_LIMIT}`).flush([makeJob()], { headers: { 'X-Total-Count': '45' } });
    await new Promise((resolve) => setTimeout(resolve));
    TestBed.tick();
    http.expectOne(`${API.migrations}?limit=20&offset=0`).flush([makeJob()], { headers: { 'X-Total-Count': '45' } });
    await TestBed.inject(ApplicationRef).whenStable();
    expect(jobs.server()).toBe(true);
    expect(jobs.total()).toBe(45);

    page.set({ index: 2, size: 20 });
    status.set('failed');
    TestBed.tick();
    http.expectOne(`${API.migrations}?limit=20&offset=40&status=failed`).flush([], { headers: { 'X-Total-Count': '41' } });
    await TestBed.inject(ApplicationRef).whenStable();
    expect(jobs.total()).toBe(41);
  });

  it('reads the total only from a numeric header', () => {
    expect(totalCount(new HttpHeaders({ 'X-Total-Count': '7' }))).toBe(7);
    expect(totalCount(new HttpHeaders({ 'X-Total-Count': 'abc' }))).toBeNull();
    expect(totalCount(new HttpHeaders())).toBeNull();
    expect(totalCount(undefined)).toBeNull();
  });

  it('sends a project with either a sample or a zip, never both', () => {
    const zip = new File(['PK'], 'coop.zip', { type: 'application/zip' });
    const sample = projectForm({ sourceLanguage: 'cobol', targetLanguage: 'rust', sampleId: 'cooperativa-cobol', file: zip, projectName: ' ', display: 'logger' });
    expect(sample.get('sampleId')).toBe('cooperativa-cobol');
    expect(sample.has('file')).toBe(false);
    expect(sample.has('projectName')).toBe(false);

    api.createProject({ sourceLanguage: 'cobol', targetLanguage: 'java', file: zip, projectName: 'coop', display: 'stdout' }, 'key-2').subscribe();
    const request = http.expectOne(API.projects);
    const body = request.request.body as FormData;
    expect(request.request.method).toBe('POST');
    expect((body.get('file') as File).name).toBe('coop.zip');
    expect(body.has('sampleId')).toBe(false);
    expect(body.get('projectName')).toBe('coop');
    expect(body.get('targetLanguage')).toBe('java');
    expect(body.get('display')).toBe('stdout');
    request.flush(makeProject({}, 'queued'), { status: 202, statusText: 'Accepted' });
  });

  it('reads one project and lists projects with the filter', async () => {
    api.getProject('P20261205-1a2b3c4d5e6f7a8b').subscribe();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());

    const status = signal<JobStatus | null>('done');
    const page = signal({ index: 0, size: 20 });
    const projects = runInInjectionContext(TestBed.inject(Injector), () => api.projects(status, page));
    TestBed.tick();
    http.expectOne(`${API.projects}?limit=${HISTORY_LIMIT}&status=done`).flush([makeProject()]);
    await TestBed.inject(ApplicationRef).whenStable();
    expect(projects.resource.value()[0].request.projectName).toBe('cooperativa');
  });

  it('carries scope=all to the detail and the download only when asked', () => {
    const injector = TestBed.inject(Injector);
    runInInjectionContext(injector, () => api.job(() => '20261204-1a2b3c4d5e6f7a8b', () => 'all'));
    runInInjectionContext(injector, () => api.project(() => 'P20261205-1a2b3c4d5e6f7a8b'));
    TestBed.tick();
    http.expectOne('/api/migrations/20261204-1a2b3c4d5e6f7a8b?scope=all');
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b');
    api.downloadProject('P20261205-1a2b3c4d5e6f7a8b', 'x.zip', 'all').subscribe();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/download?scope=all');
  });

  it('downloads the zip with the server file name', async () => {
    let name = '';
    let size = 0;
    api.downloadProject('P20261205-1a2b3c4d5e6f7a8b').subscribe(({ blob, fileName }) => {
      name = fileName;
      size = blob.size;
    });
    const request = http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/download');
    expect(request.request.responseType).toBe('blob');
    request.flush(new Blob(['PK']), { headers: { 'Content-Disposition': 'attachment; filename="cooperativa-java.zip"' } });
    expect(name).toBe('cooperativa-java.zip');
    expect(size).toBe(2);
    expect(attachmentName(null, 'x.zip')).toBe('x.zip');
  });

  it('turns a 409 blob body into a readable error', async () => {
    const failure = new Promise<unknown>((resolve) => api.downloadProject('P20261205-1a2b3c4d5e6f7a8b').subscribe({ error: resolve }));
    const body = new Blob([JSON.stringify({ error: 'conflict', message: 'El proyecto no esta terminado (estado running)', details: [] })]);
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/download').flush(body, { status: 409, statusText: 'Conflict' });
    const error = describeError(await failure);
    expect(error.kind).toBe('conflict');
    expect(error.message).toContain('estado running');
  });
});
