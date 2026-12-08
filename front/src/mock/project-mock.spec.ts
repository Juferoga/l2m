import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { firstValueFrom } from 'rxjs';
import { MockError, createFromForm, projectMock, downloadProject, downloadSample, getProject, listProjects, remigrate, resetProjectMock } from './project-mock';
import { readZip } from './zip';

function form(fields: Record<string, string | File>): FormData {
  const data = new FormData();
  for (const [key, value] of Object.entries(fields)) data.append(key, value);
  return data;
}

async function rejection(fields: Record<string, string | File>): Promise<MockError> {
  try {
    await createFromForm(form(fields));
  } catch (error) {
    return error as MockError;
  }
  throw new Error('expected a rejection');
}

describe('project mock', () => {
  beforeEach(() => resetProjectMock());
  afterEach(() => vi.useRealTimers());

  it('enforces the sampleId rules of the contract', async () => {
    const zip = new File(['PK'], 'x.zip');
    const both = await rejection({ sourceLanguage: 'cobol', targetLanguage: 'java', sampleId: 'cooperativa-cobol', file: zip });
    expect([both.status, both.code]).toEqual([400, 'validation_error']);
    expect(both.details).toContain('file y sampleId: envia solo uno de los dos');

    const neither = await rejection({ sourceLanguage: 'cobol', targetLanguage: 'java' });
    expect([neither.status, neither.code]).toEqual([400, 'validation_error']);

    const unknown = await rejection({ sourceLanguage: 'cobol', targetLanguage: 'java', sampleId: 'nada' });
    expect([unknown.status, unknown.code]).toEqual([400, 'sample_not_found']);

    const mismatch = await rejection({ sourceLanguage: 'delphi', targetLanguage: 'java', sampleId: 'cooperativa-cobol' });
    expect([mismatch.status, mismatch.code]).toEqual([400, 'validation_error']);
  });

  it('keeps the chosen display, defaults to logger and rejects other values', async () => {
    const stdout = await createFromForm(form({ sourceLanguage: 'cobol', targetLanguage: 'python', sampleId: 'cooperativa-cobol', display: 'stdout' }));
    expect(stdout.request.display).toBe('stdout');
    expect(remigrate(stdout.id, { targetLanguage: 'go' }).request.display).toBe('stdout');

    const plain = await createFromForm(form({ sourceLanguage: 'cobol', targetLanguage: 'python', sampleId: 'cooperativa-cobol' }));
    expect(plain.request.display).toBe('logger');

    const invalid = await rejection({ sourceLanguage: 'cobol', targetLanguage: 'java', sampleId: 'cooperativa-cobol', display: 'stderr' });
    expect([invalid.status, invalid.code]).toEqual([400, 'invalid_display']);
  });

  it('runs a sample from queued to done and names it after the sample', async () => {
    vi.useFakeTimers();
    const created = await createFromForm(form({ sourceLanguage: 'delphi', targetLanguage: 'go', sampleId: 'facturacion-delphi' }));
    expect(created.status).toBe('queued');
    expect(created.id).toMatch(/^P\d{8}-[0-9a-f]{16}$/);
    expect(created.request.projectName).toBe('facturacion-delphi');
    expect(() => downloadProject(created.id)).toThrow(MockError);

    vi.advanceTimersByTime(1000);
    expect(getProject(created.id).status).toBe('running');
    vi.advanceTimersByTime(2000);
    const done = getProject(created.id);
    expect(done.status).toBe('done');
    expect(done.result?.entrypoint).toBe('main.go');
    expect(done.result?.report.graph.edges.map((edge) => edge.kind)).toEqual(['uses', 'uses']);
    expect(done.result?.files.map((file) => file.path)).toContain('go.mod');
    expect(listProjects('done', 50).some((item) => item.id === created.id && !item.result)).toBe(true);

    const { blob, fileName } = downloadProject(created.id);
    expect(fileName).toBe('facturacion-delphi-go.zip');
    const entries = await readZip(await blob.arrayBuffer());
    expect(entries.map((entry) => entry.path)).toContain('main.go');
  });

  it('remigrates a stored project to another target without the zip', async () => {
    const created = await createFromForm(form({ sourceLanguage: 'delphi', targetLanguage: 'go', sampleId: 'facturacion-delphi' }));
    const again = remigrate(created.id, { targetLanguage: 'rust' });
    expect(again.id).not.toBe(created.id);
    expect(again.request).toMatchObject({ sourceLanguage: 'delphi', targetLanguage: 'rust', projectName: 'facturacion-delphi', files: created.request.files });
    expect(() => remigrate(created.id, { targetLanguage: 'go' })).toThrow(MockError);
    expect(() => remigrate(created.id, { targetLanguage: 'cobol' })).toThrow(MockError);
    expect(() => remigrate('P20261205-ffffffffffffffff', { targetLanguage: 'rust' })).toThrow(MockError);
  });

  it('zips only the house samples, with a README', async () => {
    const { blob, fileName } = downloadSample('cooperativa-cobol');
    expect(fileName).toBe('cooperativa-cobol.zip');
    const entries = await readZip(await blob.arrayBuffer());
    expect(entries.map((entry) => entry.path)).toEqual(expect.arrayContaining(['README.txt', 'copy/SOCIO.cpy']));
    expect(() => downloadSample('repo-cobol-saludo')).toThrow(MockError);
    expect(() => downloadSample('no-existe')).toThrow(MockError);
  });

  it('filters and limits the list', () => {
    expect(listProjects(null, 2).length).toBe(2);
    expect(listProjects(null, 2, 2).length).toBe(1);
    expect(listProjects('failed', 50).map((item) => item.request.projectName)).toEqual(['nomina-cooperativa']);
  });

  describe('interceptor', () => {
    let http: HttpTestingController;
    let client: HttpClient;

    beforeEach(() => {
      TestBed.configureTestingModule({ providers: [provideHttpClient(withInterceptors([projectMock])), provideHttpClientTesting()] });
      http = TestBed.inject(HttpTestingController);
      client = TestBed.inject(HttpClient);
    });

    it('answers only when the real API lacks the route', async () => {
      const list = firstValueFrom(client.get<unknown[]>('/api/projects'));
      http.expectOne('/api/projects').flush({ error: 'http_404', message: 'Not Found', details: [] }, { status: 404, statusText: 'Not Found' });
      expect((await list).length).toBe(3);
    });

    it('pages with offset and reports the filtered total', async () => {
      const list = firstValueFrom(client.get<unknown[]>('/api/projects', { params: { limit: 2, offset: 2 }, observe: 'response' }));
      http.expectOne('/api/projects?limit=2&offset=2').flush({ error: 'http_404', message: 'Not Found', details: [] }, { status: 404, statusText: 'Not Found' });
      const response = await list;
      expect(response.body?.length).toBe(1);
      expect(response.headers.get('X-Total-Count')).toBe('3');
    });

    it('stays inert when the real API answers, including its own 404', async () => {
      const list = firstValueFrom(client.get<unknown[]>('/api/projects'));
      http.expectOne('/api/projects').flush([]);
      expect(await list).toEqual([]);

      const missing = firstValueFrom(client.get('/api/projects/P20261205-ffffffffffffffff')).catch((error: { status: number; error: { error: string } }) => error);
      http.expectOne('/api/projects/P20261205-ffffffffffffffff').flush({ error: 'not_found', message: 'No existe el proyecto', details: [] }, { status: 404, statusText: 'Not Found' });
      expect((await missing as { error: { error: string } }).error.error).toBe('not_found');

      const other = firstValueFrom(client.get('/api/rules'));
      http.expectOne('/api/rules').flush({ engineVersion: '3.0.0' });
      expect(await other).toEqual({ engineVersion: '3.0.0' });
      http.verify();
    });
  });
});
