import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import type { ProjectSample } from '../../core/models';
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
    actions.querySelector<HTMLButtonElement>('button.status-action')!.click();
    http.expectOne(`/api/projects/${makeProject().id}/download`).flush(new Blob(['PK']));
    expect(created).toHaveBeenCalledOnce();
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
});

describe('MigrateProject samples', () => {
  const own: ProjectSample = { id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa ficticia', files: [{ path: 'A.cbl', content: 'x' }] };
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
  };
  let fixture: ComponentFixture<MigrateProject>;
  let http: HttpTestingController;

  beforeEach(async () => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(MigrateProject);
    fixture.detectChanges();
    http.expectOne('/api/samples/projects').flush([own, repo]);
    await fixture.whenStable();
    fixture.detectChanges();
  });

  afterEach(() => http.verify());

  function openMenu(): HTMLElement {
    const trigger = [...fixture.nativeElement.querySelectorAll('button')].find((button: HTMLButtonElement) => button.textContent?.includes('Ejemplos')) as HTMLButtonElement;
    trigger.click();
    fixture.detectChanges();
    return document.querySelector('.mg-samples-menu') as HTMLElement;
  }

  it('groups our samples apart from the pinned public repos', () => {
    const menu = openMenu();
    const groups = [...menu.querySelectorAll<HTMLElement>('[role="group"]')];
    expect(groups.map((group) => group.querySelector('.menu-group')?.textContent?.trim())).toEqual(['Ejemplos propios', 'Repos públicos (fijados por commit)']);
    expect(groups[0].querySelectorAll('[mat-menu-item]').length).toBe(1);
    const item = groups[1].querySelector<HTMLButtonElement>('.repo-item');
    expect(item?.textContent).toContain('openmainframeproject/cobol-programming-course@0123456');
    expect(item?.querySelector('.license')?.textContent).toBe('CC-BY-4.0');
    expect(item?.textContent).toContain('2 archivos · 1.234 líneas');
    expect(groups[1].getAttribute('aria-describedby')).toBe('repo-note');
    expect(menu.querySelector('#repo-note')?.textContent).toContain('nunca en tiempo de ejecución');
  });

  it('loads a repo sample like ours and links to the pinned commit', () => {
    openMenu().querySelector<HTMLButtonElement>('.repo-item')?.click();
    fixture.detectChanges();
    const section: HTMLElement = fixture.nativeElement.querySelector('.sample');
    expect(section.querySelector('.eyebrow')?.textContent).toContain('Repo público');
    const link = section.querySelector<HTMLAnchorElement>('.origin a');
    expect(link?.getAttribute('href')).toBe(repo.origen?.url);
    expect(link?.target).toBe('_blank');
    expect(link?.rel).toBe('noopener');
    expect(section.querySelector('.note')?.textContent).toContain('licencia original');

    fixture.componentInstance.submit();
    const request = http.expectOne('/api/projects');
    expect((request.request.body as FormData).get('sampleId')).toBe('ompf-cobol-curso3');
    request.flush(makeProject(), { status: 202, statusText: 'Accepted' });
  });
});
