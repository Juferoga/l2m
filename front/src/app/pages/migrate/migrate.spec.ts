import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { MATERIAL_ANIMATIONS } from '@angular/material/core';
import { MatTooltip } from '@angular/material/tooltip';
import { By } from '@angular/platform-browser';
import { Router, provideRouter } from '@angular/router';
import { PendingZip } from '../../core/pending-zip';
import { submitShortcut } from '../../core/shortcut';
import { Survey } from '../../core/survey';
import { makeJob } from '../../core/testing';
import { backoffDelay } from '../../core/polling';
import { Migrate } from './migrate';

describe('Migrate', () => {
  let fixture: ComponentFixture<Migrate>;
  let component: Migrate;
  let http: HttpTestingController;
  let element: HTMLElement;

  beforeEach(async () => {
    TestBed.configureTestingModule({
      providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting(), { provide: MATERIAL_ANIMATIONS, useValue: { animationsDisabled: true } }],
    });
    http = TestBed.inject(HttpTestingController);
    fixture = TestBed.createComponent(Migrate);
    component = fixture.componentInstance;
    element = fixture.nativeElement;
    fixture.detectChanges();
    http.expectOne('/api/samples').flush([{ id: 'valida', sourceLanguage: 'delphi', title: 'Valida', code: 'begin end.' }]);
    await fixture.whenStable();
  });

  afterEach(() => {
    vi.useRealTimers();
    http.verify();
  });

  it('blocks empty code without calling the API', async () => {
    component.submit();
    await fixture.whenStable();
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('vacío');
    http.expectNone('/api/migrations');
  });

  it('blocks code over the line limit and disables the button', async () => {
    component.code.set(Array.from({ length: 5001 }, () => 'X').join('\n'));
    await fixture.whenStable();
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('5001 líneas');
    expect(element.querySelector<HTMLButtonElement>('button.run')?.disabled).toBe(true);
  });

  it('loads a sample and switches the source language', () => {
    component.loadSample({ id: 'valida', sourceLanguage: 'delphi', title: 'Valida', code: 'begin end.' });
    expect(component.source()).toBe('delphi');
    expect(component.code()).toBe('begin end.');
  });

  it('submits, polls until done and renders the result', async () => {
    vi.useFakeTimers();
    component.code.set('IF A > 0\nEND-IF');
    component.target.set('python');
    component.submit();
    const post = http.expectOne('/api/migrations');
    expect(post.request.body).toEqual({ sourceLanguage: 'cobol', targetLanguage: 'python', code: 'IF A > 0\nEND-IF', display: 'logger' });
    post.flush(makeJob({}, 'queued'), { status: 202, statusText: 'Accepted' });
    expect(component.phase()).toBe('polling');

    vi.advanceTimersByTime(backoffDelay(0));
    http.expectOne('/api/migrations/20261204-1a2b3c4d5e6f7a8b').flush(makeJob({}, 'running'));
    expect(component.job()?.status).toBe('running');

    vi.advanceTimersByTime(backoffDelay(1));
    http.expectOne('/api/migrations/20261204-1a2b3c4d5e6f7a8b').flush(makeJob({ cacheHit: true }));
    expect(component.phase()).toBe('done');
    expect(component.output()).toContain('if (amount > 0)');
    expect(component.outputFileName()).toBe('Valida.java');
    expect(component.statusLine()).toContain('desde caché');

    vi.advanceTimersByTime(60_000);
    http.expectNone('/api/migrations/20261204-1a2b3c4d5e6f7a8b');
    vi.useRealTimers();
    await fixture.whenStable();
    expect(element.querySelector('[role="status"]')?.textContent).toContain('Completada');
  });

  it('skips polling when the API answers from cache', () => {
    component.code.set('IF A > 0\nEND-IF');
    component.submit();
    http.expectOne('/api/migrations').flush(makeJob({ cacheHit: true }), { status: 202, statusText: 'Accepted' });
    expect(component.phase()).toBe('done');
  });

  it('tells the survey about a done migration and nothing about a failed one', () => {
    const done = vi.spyOn(TestBed.inject(Survey), 'done');
    component.code.set('IF A > 0\nEND-IF');
    component.submit();
    http.expectOne('/api/migrations').flush(makeJob({}, 'failed'), { status: 202, statusText: 'Accepted' });
    expect(done).not.toHaveBeenCalled();
    component.submit();
    http.expectOne('/api/migrations').flush(makeJob(), { status: 202, statusText: 'Accepted' });
    expect(done).toHaveBeenCalledExactlyOnceWith({ jobId: makeJob().id });
  });

  it('shows a friendly message when the API is down', async () => {
    component.code.set('DISPLAY "X".');
    component.submit();
    http.expectOne('/api/migrations').flush(null, { status: 502, statusText: 'Bad Gateway' });
    await fixture.whenStable();
    expect(component.phase()).toBe('failed');
    expect(element.querySelector('.alert.offline')?.textContent).toContain('API no disponible');
  });

  it('shows API validation details on 400', async () => {
    component.code.set('DISPLAY "X".');
    component.submit();
    http
      .expectOne('/api/migrations')
      .flush({ error: 'validation', message: 'Entrada inválida', details: ['targetLanguage: no soportado'] }, { status: 400, statusText: 'Bad Request' });
    await fixture.whenStable();
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('targetLanguage: no soportado');
  });

  it('offers the DISPLAY output with logger by default, explains it and sends the choice', async () => {
    const select = element.querySelector<HTMLSelectElement>('select[name="display"]')!;
    const hint = element.querySelector(`#${select.getAttribute('aria-describedby')}`);
    expect(element.querySelector(`#${select.getAttribute('aria-labelledby')}`)?.textContent).toBe('Salida de DISPLAY');
    expect(select.closest('.cell')?.querySelector('mg-field-help button')?.getAttribute('aria-label')).toBe('Ayuda: Salida de DISPLAY');
    expect([...select.options].map((option) => option.textContent?.trim())).toEqual(['Registro (logger)', 'Consola (stdout)']);
    expect(select.value).toBe('logger');
    expect(hint?.textContent).toContain('stderr');

    select.value = 'stdout';
    select.dispatchEvent(new Event('change'));
    component.code.set('DISPLAY "X".');
    component.submit();
    const post = http.expectOne('/api/migrations');
    expect(post.request.body.display).toBe('stdout');
    post.flush({ error: 'invalid_display', message: 'La salida de DISPLAY no es valida', details: ['display: debe ser logger | stdout'] }, { status: 400, statusText: 'Bad Request' });
    await fixture.whenStable();
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('Registro (logger) o Consola (stdout)');
  });

  it('explains the file name behind a help button instead of text under the field', async () => {
    const input = element.querySelector<HTMLInputElement>('input[name="fileName"]')!;
    const cell = input.closest('.cell')!;
    expect(element.querySelector(`#${input.getAttribute('aria-labelledby')}`)?.textContent).toBe('Nombre del archivo');
    expect(cell.querySelector(':scope > .cell-hint, :scope > p')).toBeNull();
    expect(element.querySelector(`#${input.getAttribute('aria-describedby')}`)?.textContent).toContain('Nombra lo generado');
    cell.querySelector<HTMLButtonElement>('mg-field-help button')!.click();
    await fixture.whenStable();
    expect(document.querySelector('.cdk-overlay-container .panel')?.textContent).toContain('Nombra lo generado');
    expect(input.getAttribute('aria-describedby')).toBe('file-name-hint');
  });

  it('clears input, result and errors with one click', async () => {
    component.code.set('IF A > 0\nEND-IF');
    component.submit();
    http.expectOne('/api/migrations').flush(makeJob(), { status: 201, statusText: 'Created' });
    await fixture.whenStable();
    expect(component.output()).not.toBe('');
    element.querySelector<HTMLButtonElement>('button.clear')?.click();
    await fixture.whenStable();
    expect(component.code()).toBe('');
    expect(component.output()).toBe('');
    expect(component.phase()).toBe('idle');
    expect(element.querySelector<HTMLButtonElement>('button.clear')?.disabled).toBe(true);
  });

  it('keeps the draft when the page is left and opened again', async () => {
    component.source.set('delphi');
    component.target.set('python');
    component.code.set('begin end.');
    component.fileName.set('VALIDA.pas');
    fixture.destroy();

    const again = TestBed.createComponent(Migrate);
    again.detectChanges();
    http.expectOne('/api/samples').flush([]);
    await again.whenStable();
    const page = again.componentInstance;
    expect([page.source(), page.target(), page.code(), page.fileName()]).toEqual(['delphi', 'python', 'begin end.', 'VALIDA.pas']);
    expect(again.nativeElement.querySelector('input[name="fileName"]').value).toBe('VALIDA.pas');
  });

  it('submits with Ctrl+Enter', () => {
    component.code.set('DISPLAY "X".');
    element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true }));
    http.expectOne('/api/migrations').flush(makeJob());
    expect(component.phase()).toBe('done');
  });

  it('announces the shortcut of this platform on Migrar', () => {
    const { label, keys } = submitShortcut();
    const run = fixture.debugElement.query(By.css('.setup button.run'));
    expect(run.nativeElement.getAttribute('aria-keyshortcuts')).toBe(keys);
    expect(run.injector.get(MatTooltip).message).toBe(`Migrar (${label})`);
  });

  it('sends a valid idempotency key and a new one on every submit', () => {
    component.code.set('DISPLAY "X".');
    component.submit();
    const first = http.expectOne('/api/migrations');
    const key = first.request.headers.get('Idempotency-Key');
    expect(key).toMatch(/^[A-Za-z0-9._:-]{1,128}$/);
    first.flush({ error: 'idempotency_key_reused', message: 'x', details: [] }, { status: 422, statusText: 'Unprocessable Entity' });
    expect(component.error()?.kind).toBe('conflict');

    component.submit();
    const second = http.expectOne('/api/migrations');
    expect(second.request.headers.get('Idempotency-Key')).not.toBe(key);
    second.flush(makeJob());
  });

  it('jumps to a reported line in the input editor', async () => {
    component.code.set('A\nB\nC');
    component.job.set(makeJob());
    await fixture.whenStable();
    const lineButton = [...element.querySelectorAll<HTMLButtonElement>('table.warnings .line-link')].find((button) => button.textContent?.trim() === '3');
    lineButton!.click();
    await fixture.whenStable();
    expect(element.querySelector('mg-code-editor .cm-flash-line')?.textContent).toBe('C');
  });

  it('keeps Migrar disabled until there is code and places it in the setup strip', async () => {
    const run = () => element.querySelector<HTMLButtonElement>('.setup button.run')!;
    expect(element.querySelector('.head button.run')).toBeNull();
    expect(run().disabled).toBe(true);
    component.code.set('   \n\t ');
    await fixture.whenStable();
    expect(run().disabled).toBe(true);
    component.code.set('DISPLAY "X".');
    await fixture.whenStable();
    expect(run().disabled).toBe(false);
  });

  it('shows the empty state outside the editor and pastes from the clipboard', async () => {
    expect(element.querySelector('mg-code-editor')?.textContent).not.toContain('Pega');
    expect(element.querySelector('.empty-input')?.textContent).toContain('Pega tu programa COBOL, suelta aquí el archivo o carga un ejemplo.');
    expect(element.querySelector('.empty-note')?.textContent).toContain('Suelta un .zip para migrar un proyecto completo.');
    const readText = vi.fn().mockResolvedValue('DISPLAY "X".');
    Object.defineProperty(navigator, 'clipboard', { value: { readText }, configurable: true });
    element.querySelector<HTMLButtonElement>('.empty-action')!.click();
    await vi.waitFor(() => expect(component.code()).toBe('DISPLAY "X".'));
    await fixture.whenStable();
    expect(element.querySelector('.empty-input')).toBeNull();
    delete (navigator as { clipboard?: unknown }).clipboard;
  });

  it('downloads the report once there is a result', async () => {
    const download = () => element.querySelector<HTMLButtonElement>('button.report-download')!;
    expect(download().disabled).toBe(true);
    component.code.set('IF A > 0\nEND-IF');
    component.submit();
    http.expectOne('/api/migrations').flush(makeJob());
    await fixture.whenStable();
    const created = vi.fn((_blob: Blob) => 'blob:report');
    Object.assign(URL, { createObjectURL: created, revokeObjectURL: vi.fn() });
    download().click();
    expect(created).toHaveBeenCalledOnce();
    const text = await created.mock.calls[0][0].text();
    expect(text).toContain('## Pendientes por revisar (2)');
    expect(text).toContain('| 3 | COBOL-ALTER | Error | ALTER no soportado |');
  });

  function fileEvent(type: string, file: File): Event {
    const event = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(event, 'dataTransfer', { value: { files: [file], types: ['Files'] } });
    return event;
  }

  it('takes a zip dropped on the editor to the project flow instead of pasting it', () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    component.source.set('delphi');
    component.target.set('go');
    const file = new File(['PK'], 'facturas.zip', { type: 'application/zip' });
    const editor = element.querySelector('mg-code-editor')!;
    const reached = vi.fn();
    editor.addEventListener('drop', reached);
    const drop = fileEvent('drop', file);
    editor.dispatchEvent(drop);
    expect(drop.defaultPrevented).toBe(true);
    expect(reached).not.toHaveBeenCalled();
    expect(component.code()).toBe('');
    expect(navigate).toHaveBeenCalledWith('/migrar/proyecto');
    expect(TestBed.inject(PendingZip).take()).toEqual({ file, sourceLanguage: 'delphi', targetLanguage: 'go' });
  });

  it('also catches a zip dropped anywhere on the page, recognized by its type', () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    const over = fileEvent('dragover', new File(['PK'], 'x.zip'));
    element.querySelector('.page')!.dispatchEvent(over);
    expect(over.defaultPrevented).toBe(true);
    const file = new File(['PK'], 'SIN-EXTENSION', { type: 'application/x-zip-compressed' });
    element.querySelector('.setup')!.dispatchEvent(fileEvent('drop', file));
    expect(navigate).toHaveBeenCalledWith('/migrar/proyecto');
    expect(TestBed.inject(PendingZip).take()?.file).toBe(file);
  });

  it('leaves other dropped files alone', () => {
    const navigate = vi.spyOn(TestBed.inject(Router), 'navigateByUrl').mockResolvedValue(true);
    const drop = fileEvent('drop', new File(['IF A'], 'VALIDA.cbl', { type: 'text/plain' }));
    element.querySelector('.setup')!.dispatchEvent(drop);
    expect(drop.defaultPrevented).toBe(false);
    expect(navigate).not.toHaveBeenCalled();
    expect(TestBed.inject(PendingZip).take()).toBeNull();
  });
});
