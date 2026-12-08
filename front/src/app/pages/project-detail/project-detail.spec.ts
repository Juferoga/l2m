import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { Location } from '@angular/common';
import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { type Navigation, Router, provideRouter } from '@angular/router';
import { Loading } from '../../core/loading';
import { makeProject, signInAs } from '../../core/testing';
import { ProjectDetail } from './project-detail';

describe('ProjectDetail', () => {
  let http: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
    http = TestBed.inject(HttpTestingController);
  });

  afterEach(() => http.verify());

  async function render(id = 'P20261205-1a2b3c4d5e6f7a8b') {
    const fixture = TestBed.createComponent(ProjectDetail);
    fixture.componentRef.setInput('id', id);
    fixture.detectChanges();
    return fixture;
  }

  it('renders the header, stats, tabs and the generated files', async () => {
    const fixture = await render();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    expect(element.querySelector('h1')?.textContent).toContain('cooperativa');
    expect(element.querySelector('h1 .status')?.textContent).toContain('Completada');
    expect(element.querySelector('mg-project-stats')?.textContent).toContain('95%');
    const tabs = [...element.querySelectorAll('[role="tab"]')].map((tab) => tab.textContent?.trim());
    expect(tabs).toEqual(['Archivos (4)', 'Reporte', 'Dependencias', 'Ignorados (1)', 'Eventos']);
    expect(element.querySelector('mg-file-tree .tag')?.closest('button')?.title).toBe('src/main/java/app/migrated/Coopmain.java');
    expect(element.querySelector('.pane-head .file-name')?.textContent).toContain('src/main/java/app/migrated/Coopmain.java');
  });

  it('shows the DISPLAY output chosen for the project', async () => {
    const fixture = await render();
    const project = makeProject();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush({ ...project, request: { ...project.request, display: 'stdout' } });
    await fixture.whenStable();
    expect((fixture.nativeElement as HTMLElement).querySelector('.facts')?.textContent).toContain('salida stdout');
  });

  it('opens the generated file of a source path', async () => {
    const fixture = await render();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());
    await fixture.whenStable();
    fixture.componentInstance.openSource('CALCINT.cbl', 7);
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('.pane-head .file-name')?.textContent).toContain('Calcint.java');
  });

  it('explains a missing project', async () => {
    const fixture = await render('P20261205-ffffffffffffffff');
    http.expectOne('/api/projects/P20261205-ffffffffffffffff').flush({ error: 'not_found', message: 'No existe', details: [] }, { status: 404, statusText: 'Not Found' });
    await fixture.whenStable();
    const alert = fixture.nativeElement.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain('No existe o no pertenece a tu usuario.');
    expect(alert?.querySelector('a')?.getAttribute('href')).toBe('/historial/proyectos');
  });

  function backButton(element: HTMLElement): HTMLButtonElement {
    return [...element.querySelectorAll<HTMLButtonElement>('.head-actions button')].find((button) => button.textContent?.includes('Volver'))!;
  }

  it('goes back to where the user came from', async () => {
    const router = TestBed.inject(Router);
    const location = TestBed.inject(Location);
    Object.defineProperty(router, 'lastSuccessfulNavigation', { get: () => signal({ previousNavigation: {} } as Navigation), configurable: true });
    const back = vi.spyOn(location, 'back').mockImplementation(() => undefined);
    const navigate = vi.spyOn(router, 'navigateByUrl').mockResolvedValue(true);
    const fixture = await render();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());
    await fixture.whenStable();
    backButton(fixture.nativeElement).click();
    expect(back).toHaveBeenCalledOnce();
    expect(navigate).not.toHaveBeenCalled();
  });

  it('falls back to the project history without previous navigation', async () => {
    const router = TestBed.inject(Router);
    const back = vi.spyOn(TestBed.inject(Location), 'back').mockImplementation(() => undefined);
    const navigate = vi.spyOn(router, 'navigateByUrl').mockResolvedValue(true);
    const fixture = await render();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());
    await fixture.whenStable();
    backButton(fixture.nativeElement).click();
    expect(navigate).toHaveBeenCalledWith('/historial/proyectos');
    expect(back).not.toHaveBeenCalled();
  });

  it('downloads the zip with the shared helper', async () => {
    const fixture = await render();
    http.expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b').flush(makeProject());
    await fixture.whenStable();
    const created = vi.fn(() => 'blob:zip');
    Object.assign(URL, { createObjectURL: created, revokeObjectURL: vi.fn() });
    const download = [...fixture.nativeElement.querySelectorAll('.head-actions button')].find((button: HTMLButtonElement) => button.textContent?.includes('Descargar zip')) as HTMLButtonElement;
    download.click();
    http
      .expectOne('/api/projects/P20261205-1a2b3c4d5e6f7a8b/download')
      .flush(new Blob(['PK']), { headers: { 'Content-Disposition': 'attachment; filename="cooperativa-java.zip"' } });
    expect(created).toHaveBeenCalledOnce();
    expect(fixture.nativeElement.querySelector('[role="alert"]')).toBeNull();
  });

  describe('migrating to another language', () => {
    const original = 'P20261205-1a2b3c4d5e6f7a8b';
    const copy = 'P20261205-9c8b7a6d5e4f3a2b';

    it('offers the other targets and opens the new project once created', async () => {
      await signInAs('migrador');
      const navigate = vi.spyOn(TestBed.inject(Router), 'navigate').mockResolvedValue(true);
      const fixture = await render();
      http.expectOne(`/api/projects/${original}`).flush(makeProject());
      await fixture.whenStable();
      const element: HTMLElement = fixture.nativeElement;
      const select = element.querySelector<HTMLSelectElement>('.head-actions .remigrate select')!;
      expect([...select.options].map((option) => option.value)).toEqual(['node', 'python', 'go', 'rust']);
      expect(element.querySelector('.remigrate .cell-label')?.textContent).toContain('Migrar a');
      fixture.componentInstance.remigrateTarget.set('python');
      await fixture.whenStable();
      const run = element.querySelector<HTMLButtonElement>('.remigrate-run')!;
      expect(run.getAttribute('aria-label')).toBe('Migrar cooperativa a Python');
      const track = vi.spyOn(TestBed.inject(Loading), 'track');
      run.click();
      expect(track).toHaveBeenCalledWith(expect.anything(), { label: 'Migrando cooperativa a Python…' });
      const post = http.expectOne(`/api/projects/${original}/remigrate`);
      expect(post.request.body).toEqual({ targetLanguage: 'python' });
      expect(post.request.headers.get('Idempotency-Key')).toMatch(/^[A-Za-z0-9._:-]{1,128}$/);
      expect(fixture.componentInstance.remigrating()).toBe(true);
      post.flush(makeProject({ id: copy, request: { ...makeProject().request, targetLanguage: 'python' } }, 'queued'), { status: 202, statusText: 'Accepted' });
      expect(navigate).toHaveBeenCalledWith(['/historial/proyectos', copy]);
      expect(fixture.componentInstance.remigrating()).toBe(false);
    });

    it('shows the progress of a project that is still running', async () => {
      const fixture = await render(copy);
      http.expectOne(`/api/projects/${copy}`).flush(makeProject({ id: copy, request: { ...makeProject().request, targetLanguage: 'python' } }, 'running'));
      await fixture.whenStable();
      const status: HTMLElement = fixture.nativeElement.querySelector('.run-status');
      expect(status.querySelector('mat-progress-bar')).not.toBeNull();
      expect(status.querySelector('[role="status"]')?.textContent).toContain('En curso');
      expect(status.textContent).toContain('COBOL → Python');
    });

    it('keeps the scope of an admin and explains a rejection', async () => {
      await signInAs('admin');
      const fixture = TestBed.createComponent(ProjectDetail);
      fixture.componentRef.setInput('id', original);
      fixture.componentRef.setInput('scope', 'all');
      fixture.detectChanges();
      http.expectOne(`/api/projects/${original}?scope=all`).flush(makeProject());
      await fixture.whenStable();
      fixture.nativeElement.querySelector('.remigrate-run').click();
      http
        .expectOne(`/api/projects/${original}/remigrate?scope=all`)
        .flush({ error: 'validation_error', message: 'La solicitud no es valida', details: ['targetLanguage: el proyecto ya esta en java; elige otro destino'] }, { status: 400, statusText: 'Bad Request' });
      await fixture.whenStable();
      expect(fixture.nativeElement.querySelector('[role="alert"]')?.textContent).toContain('ya esta en java');
    });

    it('is hidden for the read-only auditor', async () => {
      await signInAs('auditor');
      const fixture = await render();
      http.expectOne(`/api/projects/${original}`).flush(makeProject());
      await fixture.whenStable();
      expect(fixture.nativeElement.querySelector('.remigrate')).toBeNull();
    });
  });
});
