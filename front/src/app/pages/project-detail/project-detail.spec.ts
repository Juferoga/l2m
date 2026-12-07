import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { Location } from '@angular/common';
import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { type Navigation, Router, provideRouter } from '@angular/router';
import { makeProject } from '../../core/testing';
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
});
