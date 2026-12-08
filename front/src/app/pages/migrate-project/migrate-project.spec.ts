import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { MatDialog, type MatDialogRef } from '@angular/material/dialog';
import { MatTooltip } from '@angular/material/tooltip';
import { By } from '@angular/platform-browser';
import { provideRouter } from '@angular/router';
import { of } from 'rxjs';
import type { ProjectSample } from '../../core/models';
import { COVER_DELAY_MS, Loading } from '../../core/loading';
import { PendingZip } from '../../core/pending-zip';
import { submitShortcut } from '../../core/shortcut';
import { Survey } from '../../core/survey';
import { makeProject } from '../../core/testing';
import { MigrateProject } from './migrate-project';

describe('MigrateProject', () => {
  let fixture: ComponentFixture<MigrateProject>;
  let component: MigrateProject;
  let http: HttpTestingController;

  beforeEach(async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(MigrateProject);
    component = fixture.componentInstance;
    fixture.detectChanges();
    http.expectOne('/api/samples/projects').flush([]);
    await fixture.whenStable();
  });

  afterEach(() => http.verify());

  it('keeps Migrar proyecto disabled without a zip or sample, inside the setup strip', async () => {
    const element: HTMLElement = fixture.nativeElement;
    const run = () => element.querySelector<HTMLButtonElement>('.setup button.run')!;
    expect(element.querySelector('.head button.run')).toBeNull();
    expect(run().disabled).toBe(true);
    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    await fixture.whenStable();
    expect(run().disabled).toBe(false);
    component.file.set(null);
    component.sample.set({ id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa', files: [{ path: 'A.cbl', content: 'x' }] });
    await fixture.whenStable();
    expect(run().disabled).toBe(false);
  });

  it('keeps the draft when the page is left and opened again', async () => {
    const file = new File(['PK'], 'coop.zip', { type: 'application/zip' });
    component.source.set('delphi');
    component.target.set('go');
    component.file.set(file);
    component.projectName.set('cooperativa');
    fixture.destroy();

    const again = TestBed.createComponent(MigrateProject);
    again.detectChanges();
    http.expectOne('/api/samples/projects').flush([]);
    await again.whenStable();
    const page = again.componentInstance;
    expect([page.source(), page.target(), page.file(), page.projectName()]).toEqual(['delphi', 'go', file, 'cooperativa']);
    const element: HTMLElement = again.nativeElement;
    expect(element.querySelector<HTMLButtonElement>('.setup button.run')?.disabled).toBe(false);
  });

  it('offers the DISPLAY output with logger by default and sends the choice in the form', async () => {
    const element: HTMLElement = fixture.nativeElement;
    const select = element.querySelector<HTMLSelectElement>('.setup select[name="display"]')!;
    expect(select.value).toBe('logger');
    expect(element.querySelector(`#${select.getAttribute('aria-labelledby')}`)?.textContent).toBe('Salida de DISPLAY');
    expect(element.querySelector(`#${select.getAttribute('aria-describedby')}`)?.textContent).toContain('ACCEPT, ReadLn');
    select.closest('.cell')!.querySelector<HTMLButtonElement>('mg-field-help button')!.click();
    await fixture.whenStable();
    expect(document.querySelector('.cdk-overlay-container .panel')?.textContent).toContain('stderr');
    expect(select.getAttribute('aria-describedby')).toBe('project-display-hint');

    select.value = 'stdout';
    select.dispatchEvent(new Event('change'));
    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    component.submit();
    const request = http.expectOne('/api/projects');
    expect((request.request.body as FormData).get('display')).toBe('stdout');
    request.flush({ error: 'invalid_display', message: 'x', details: ['display: debe ser logger | stdout'] }, { status: 400, statusText: 'Bad Request' });
    expect(component.error()?.message).toBe('La salida de DISPLAY debe ser Registro (logger) o Consola (stdout).');
  });

  it('keeps a chosen sample as the draft', () => {
    const sample: ProjectSample = { id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa', files: [] };
    component.selectSample(sample);
    fixture.destroy();
    expect(TestBed.createComponent(MigrateProject).componentInstance.sample()).toBe(sample);
  });

  it('announces the shortcut on Migrar proyecto and submits with it', () => {
    const { label, keys } = submitShortcut();
    const run = fixture.debugElement.query(By.css('.setup button.run'));
    expect(run.nativeElement.getAttribute('aria-keyshortcuts')).toBe(keys);
    expect(run.injector.get(MatTooltip).message).toBe(`Migrar proyecto (${label})`);

    const plain = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true });
    fixture.nativeElement.dispatchEvent(plain);
    expect(plain.defaultPrevented).toBe(false);

    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    const shortcut = new KeyboardEvent('keydown', { key: 'Enter', metaKey: true, bubbles: true, cancelable: true });
    fixture.nativeElement.dispatchEvent(shortcut);
    expect(shortcut.defaultPrevented).toBe(true);
    http.expectOne('/api/projects').flush(makeProject());
    expect(component.phase()).toBe('done');
  });

  it('offers the zip download next to Ver proyecto when the migration ends', async () => {
    const element: HTMLElement = fixture.nativeElement;
    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    component.submit();
    http.expectOne('/api/projects').flush(makeProject(), { status: 202, statusText: 'Accepted' });
    await fixture.whenStable();
    const actions = element.querySelector('.status-actions')!;
    expect(actions.querySelector('a')?.textContent).toContain('Ver proyecto');
    const created = vi.fn(() => 'blob:zip');
    Object.assign(URL, { createObjectURL: created, revokeObjectURL: vi.fn() });
    const track = vi.spyOn(TestBed.inject(Loading), 'track');
    actions.querySelector<HTMLButtonElement>('button.status-action')!.click();
    expect(track).toHaveBeenCalledWith(expect.anything(), { label: 'Descargando cooperativa-java.zip…', detachable: true });
    http.expectOne(`/api/projects/${makeProject().id}/download`).flush(new Blob(['PK']));
    expect(created).toHaveBeenCalledOnce();
  });

  it('tells the survey about a done project and nothing about a failed one', () => {
    const done = vi.spyOn(TestBed.inject(Survey), 'done');
    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    component.submit();
    http.expectOne('/api/projects').flush(makeProject({}, 'failed'), { status: 202, statusText: 'Accepted' });
    expect(done).not.toHaveBeenCalled();
    component.submit();
    http.expectOne('/api/projects').flush(makeProject(), { status: 202, statusText: 'Accepted' });
    expect(done).toHaveBeenCalledExactlyOnceWith({ projectId: makeProject().id });
  });

  it('sends an idempotency key and a new one on every submit', () => {
    component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    component.submit();
    const first = http.expectOne('/api/projects');
    const key = first.request.headers.get('Idempotency-Key');
    expect(key).toMatch(/^[A-Za-z0-9._:-]{1,128}$/);
    first.flush({ error: 'idempotency_key_reused', message: 'x', details: [] }, { status: 422, statusText: 'Unprocessable Entity' });
    expect(component.error()?.kind).toBe('conflict');

    component.submit();
    const second = http.expectOne('/api/projects');
    expect(second.request.headers.get('Idempotency-Key')).not.toBe(key);
    second.flush(makeProject(), { status: 202, statusText: 'Accepted' });
    expect(component.phase()).toBe('done');
  });

  describe('when it takes long', () => {
    let loading: Loading;

    beforeEach(() => {
      vi.useFakeTimers();
      loading = TestBed.inject(Loading);
      component.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    });

    afterEach(() => vi.useRealTimers());

    it('covers the upload and the processing, with the progress in the status line', () => {
      const running = makeProject({ events: [{ jobId: 'P1', ts: '2026-12-05T10:00:01Z', phase: 'parse', level: 'info', message: 'x' }] }, 'running');
      component.submit();
      vi.advanceTimersByTime(COVER_DELAY_MS - 1);
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(1);
      const cover = loading.cover()!;
      expect(cover.detachable).toBe(true);
      const label = () => (typeof cover.label === 'function' ? cover.label() : cover.label);
      expect(label()).toBe('Subiendo coop.zip…');

      http.expectOne('/api/projects').flush(running, { status: 202, statusText: 'Accepted' });
      expect(loading.cover()).not.toBeNull();
      expect(label()).toBe('Migrando cooperativa… · En curso · 3 archivos · Parseo');

      vi.advanceTimersByTime(5000);
      http.expectOne(`/api/projects/${running.id}`).flush(makeProject());
      expect(component.phase()).toBe('done');
      expect(loading.cover()).toBeNull();
    });

    it('keeps migrating in the background once the screen is dismissed', () => {
      const running = makeProject({}, 'running');
      component.submit();
      http.expectOne('/api/projects').flush(running, { status: 202, statusText: 'Accepted' });
      vi.advanceTimersByTime(COVER_DELAY_MS);
      expect(loading.cover()).not.toBeNull();

      loading.release();
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(5000);
      expect(loading.visible()).toBe(false);
      expect(component.phase()).toBe('polling');
      http.match(`/api/projects/${running.id}`).forEach((request) => request.flush(makeProject()));
      expect(component.phase()).toBe('done');
    });

    it('lets go of the screen when the upload fails', () => {
      component.submit();
      vi.advanceTimersByTime(COVER_DELAY_MS);
      http.expectOne('/api/projects').flush({ error: 'invalid', message: 'x', details: [] }, { status: 400, statusText: 'Bad Request' });
      expect(component.phase()).toBe('failed');
      expect(loading.cover()).toBeNull();
    });
  });
});

describe('MigrateProject samples', () => {
  const own: ProjectSample = {
    id: 'cooperativa-cobol',
    sourceLanguage: 'cobol',
    title: 'Cooperativa ficticia',
    files: [{ path: 'A.cbl', content: 'x' }],
    nivel: 'medio',
    cobertura: { java: 0.473 },
    descargable: true,
  };
  const repo: ProjectSample = {
    id: 'ompf-cobol-curso3',
    sourceLanguage: 'cobol',
    title: 'Curso COBOL 3',
    files: [
      { path: 'curso3/A.cbl', content: 'x' },
      { path: 'curso3/B.cbl', content: 'y' },
    ],
    origen: {
      repo: 'openmainframeproject/cobol-programming-course',
      commit: '0123456789abcdef0123456789abcdef01234567',
      url: 'https://github.com/openmainframeproject/cobol-programming-course/tree/0123456789abcdef0123456789abcdef01234567/curso3',
      licencia: 'CC-BY-4.0',
      ruta: 'curso3',
    },
    archivos: 2,
    lineas: 1234,
    nivel: 'medio',
    cobertura: { java: 0.7431, go: 0.7431 },
    descargable: false,
  };
  const delphi: ProjectSample = { id: 'facturacion-delphi', sourceLanguage: 'delphi', title: 'Facturación', files: [], nivel: 'basico', descargable: true };
  let fixture: ComponentFixture<MigrateProject>;
  let http: HttpTestingController;

  beforeEach(async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(MigrateProject);
    fixture.detectChanges();
    http.expectOne('/api/samples/projects').flush([own, repo, delphi]);
    await fixture.whenStable();
    fixture.detectChanges();
  });

  afterEach(() => {
    TestBed.inject(MatDialog).closeAll();
    http.verify();
  });

  async function openCatalog(): Promise<HTMLElement> {
    const trigger = [...fixture.nativeElement.querySelectorAll('button')].find((button: HTMLButtonElement) => button.textContent?.includes('Ejemplos')) as HTMLButtonElement;
    expect(trigger.getAttribute('aria-haspopup')).toBe('dialog');
    trigger.click();
    fixture.detectChanges();
    await fixture.whenStable();
    return document.querySelector('mg-sample-dialog') as HTMLElement;
  }

  function item(dialog: HTMLElement, title: string): HTMLElement {
    return [...dialog.querySelectorAll<HTMLElement>('.item')].find((entry) => entry.textContent?.includes(title)) as HTMLElement;
  }

  it('opens the catalog on the current language with level, origin and coverage tags', async () => {
    fixture.componentInstance.target.set('go');
    const dialog = await openCatalog();
    expect(dialog.querySelector('h2')?.textContent).toBe('Ejemplos de proyecto');
    expect([...dialog.querySelectorAll('.item-title')].map((title) => title.textContent)).toEqual(['Cooperativa ficticia', 'Curso COBOL 3']);
    const tags = (title: string) => [...item(dialog, title).querySelectorAll('.tag')].map((tag) => tag.textContent?.trim());
    expect(tags('Curso COBOL 3')).toEqual(['COBOL', 'Medio', 'Repo público', '≈ 74 % traducido en Go']);
    expect(tags('Cooperativa ficticia')).toEqual(['COBOL', 'Medio', 'De la casa', '≈ 47 % traducido en Java']);
    const repoItem = item(dialog, 'Curso COBOL 3');
    expect(repoItem.textContent).toContain('openmainframeproject/cobol-programming-course@0123456');
    expect(repoItem.querySelector('.license')?.textContent).toBe('CC-BY-4.0');
    expect(repoItem.textContent).toContain('2 archivos · 1.234 líneas');
    const github = repoItem.querySelector<HTMLAnchorElement>('a');
    expect(github?.getAttribute('href')).toBe(repo.origen?.url);
    expect(github?.target).toBe('_blank');
    expect(github?.rel).toBe('noopener noreferrer');
    expect(dialog.querySelector('.notes')?.textContent).toContain('nunca en tiempo de ejecución');
    expect(dialog.querySelector('.notes')?.textContent).toContain('200 archivos, 64 KiB y 5000 líneas');
  });

  it('loads a repo sample like ours and links to the pinned commit', async () => {
    const dialog = await openCatalog();
    item(dialog, 'Curso COBOL 3').querySelector<HTMLButtonElement>('button')!.click();
    await vi.waitFor(() => expect(fixture.componentInstance.sample()).toBe(repo));
    fixture.detectChanges();
    const section: HTMLElement = fixture.nativeElement.querySelector('.sample');
    expect(section.querySelector('.eyebrow')?.textContent).toContain('Repo público');
    const link = section.querySelector<HTMLAnchorElement>('.origin a');
    expect(link?.getAttribute('href')).toBe(repo.origen?.url);
    expect(link?.target).toBe('_blank');
    expect(link?.rel).toBe('noopener noreferrer');
    expect(section.querySelector('.note')?.textContent).toContain('licencia original');

    fixture.componentInstance.submit();
    const request = http.expectOne('/api/projects');
    expect((request.request.body as FormData).get('sampleId')).toBe('ompf-cobol-curso3');
    request.flush(makeProject(), { status: 202, statusText: 'Accepted' });
  });

  it('downloads a house sample as a zip without leaving the page', async () => {
    const created = vi.fn(() => 'blob:zip');
    Object.assign(URL, { createObjectURL: created, revokeObjectURL: vi.fn() });
    const dialog = await openCatalog();
    const download = [...item(dialog, 'Cooperativa ficticia').querySelectorAll('button')].find((button) => button.textContent?.includes('Descargar .zip'))!;
    download.click();
    fixture.detectChanges();
    http
      .expectOne('/api/samples/projects/cooperativa-cobol/zip')
      .flush(new Blob(['PK']), { headers: { 'Content-Disposition': 'attachment; filename="cooperativa-cobol.zip"' } });
    expect(created).toHaveBeenCalledOnce();
    expect(fixture.componentInstance.sample()).toBeNull();
  });
});

function spyDialog(answer: () => string | undefined) {
  return vi.spyOn(TestBed.inject(MatDialog), 'open').mockImplementation(() => ({ afterClosed: () => of(answer()) }) as unknown as MatDialogRef<unknown>);
}

describe('MigrateProject name dialog', () => {
  let http: HttpTestingController;
  let open: ReturnType<typeof spyDialog>;
  let answer: string | undefined;

  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    answer = undefined;
    open = spyDialog(() => answer);
  });

  afterEach(() => http.verify());

  async function render(): Promise<ComponentFixture<MigrateProject>> {
    const fixture = TestBed.createComponent(MigrateProject);
    fixture.detectChanges();
    http.expectOne('/api/samples/projects').flush([]);
    await fixture.whenStable();
    return fixture;
  }

  const zip = () => new File(['PK'], 'nomina final.zip', { type: 'application/zip' });

  it('asks for the name when a zip is dropped and keeps the accepted one', async () => {
    const fixture = await render();
    const component = fixture.componentInstance;
    component.sample.set({ id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'C', files: [] });
    answer = 'nomina_2026';
    const file = zip();
    component.setFile(file);
    expect(open).toHaveBeenCalledOnce();
    expect(open.mock.calls[0][1]).toMatchObject({ data: { fileName: 'nomina final.zip', size: 2 }, panelClass: 'mg-dialog' });
    expect(component.projectName()).toBe('nomina_2026');
    expect(component.file()).toBe(file);
    expect(component.sample()).toBeNull();
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('input[name="projectName"]').value).toBe('nomina_2026');

    component.submit();
    const request = http.expectOne('/api/projects');
    expect((request.request.body as FormData).get('projectName')).toBe('nomina_2026');
    request.flush(makeProject(), { status: 202, statusText: 'Accepted' });
  });

  it('keeps the zip with the default name when the dialog is cancelled', async () => {
    const fixture = await render();
    const component = fixture.componentInstance;
    component.projectName.set('anterior');
    component.setFile(zip());
    expect(component.projectName()).toBe('');
    expect(component.file()?.name).toBe('nomina final.zip');
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('input[name="projectName"]').placeholder).toBe('nomina-final (opcional)');
    expect(fixture.nativeElement.querySelector('.setup button.run').disabled).toBe(false);
  });

  it('skips the dialog for a file that is not a valid zip and shows why', async () => {
    const fixture = await render();
    fixture.componentInstance.setFile(new File(['x'], 'notas.txt'));
    await fixture.whenStable();
    expect(open).not.toHaveBeenCalled();
    expect(fixture.nativeElement.querySelector('[role="alert"]')?.textContent).toContain('no es un .zip');
  });

  it('picks up a zip dropped on the single-file page, with its languages and the dialog', async () => {
    const file = zip();
    TestBed.inject(PendingZip).put({ file, sourceLanguage: 'delphi', targetLanguage: 'rust' });
    answer = 'facturas';
    const fixture = await render();
    const component = fixture.componentInstance;
    expect(component.file()).toBe(file);
    expect(component.source()).toBe('delphi');
    expect(component.target()).toBe('rust');
    expect(open).toHaveBeenCalledOnce();
    expect(component.projectName()).toBe('facturas');
    expect(TestBed.inject(PendingZip).take()).toBeNull();
  });
});
