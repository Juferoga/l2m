import { TestBed } from '@angular/core/testing';
import { makeJob } from '../core/testing';
import { ReportPanel, metricChips, sortWarnings } from './report-panel';

describe('ReportPanel', () => {
  it('builds metric chips from the job', () => {
    const chips = metricChips(makeJob());
    expect(chips.map((chip) => `${chip.label}=${chip.value}`)).toEqual([
      'cobertura=75%',
      'líneas origen=6',
      'líneas destino=5',
      'reglas=2',
      'pendientes=1',
      'tiempo=3 ms',
    ]);
    expect(metricChips(null)).toEqual([]);
  });

  it('sorts warnings by severity and line', () => {
    const sorted = sortWarnings(makeJob().result!.report.warnings);
    expect(sorted.map((warning) => warning.code)).toEqual(['COBOL-ALTER', 'COBOL-GOTO']);
  });

  it('renders rules with clickable line numbers', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    const job = makeJob();
    fixture.componentRef.setInput('job', makeJob({ result: { ...job.result!, report: { ...job.result!.report, warnings: [] } } }));
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    const selected: number[] = [];
    fixture.componentInstance.lineSelected.subscribe((line) => selected.push(line));

    expect(element.querySelector('.summary')?.textContent).toContain('3 de 4 sentencias');
    const rules = element.querySelectorAll('.rule');
    expect(rules.length).toBe(2);
    expect(rules[0].textContent).toContain('COBOL-IF');
    expect(rules[0].textContent).toContain('×2');
    const lineButtons = rules[0].querySelectorAll<HTMLButtonElement>('button');
    expect([...lineButtons].map((button) => button.textContent?.trim())).toEqual(['1', '4']);
    lineButtons[1].click();
    expect(selected).toEqual([4]);
    expect(element.querySelector('[role="tab"][aria-selected="true"]')?.textContent).toContain('Reporte');
  });

  it('opens on the pending tab when there is something to review', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    fixture.componentRef.setInput('job', makeJob());
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    expect(element.querySelector('[role="tab"][aria-selected="true"]')?.textContent).toContain('Pendientes por revisar (2)');
    const rows = [...element.querySelectorAll('table.warnings .mat-mdc-row')];
    expect(rows.map((row) => [...row.querySelectorAll('td')].map((cell) => cell.textContent?.trim()))).toEqual([
      ['Error', 'COBOL-ALTER', '3', 'ALTER no soportado'],
      ['Advertencia', 'COBOL-GOTO', '7', 'GO TO sin equivalente directo'],
    ]);
  });

  it('separates blocking pending items and says the code does not behave the same', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    const job = makeJob();
    const warnings = [
      ...job.result!.report.warnings,
      { line: 9, code: 'COBOL-UNKNOWN', severity: 'blocking' as const, message: 'IF con EXIT PARAGRAPH sin traducir' },
    ];
    fixture.componentRef.setInput('job', makeJob({ result: { ...job.result!, report: { ...job.result!.report, warnings } } }));
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;

    expect(element.querySelector('.blocking-note')?.textContent?.trim()).toBe(
      'La migración tiene 1 pendiente bloqueante: el código generado no se comporta igual al original.',
    );
    const first = element.querySelector('table.warnings .mat-mdc-row');
    expect([...first!.querySelectorAll('td')].map((cell) => cell.textContent?.trim())).toEqual(['Bloqueante', 'COBOL-UNKNOWN', '9', 'IF con EXIT PARAGRAPH sin traducir']);
  });

  it('does not warn about blocking items in reports that have none', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    fixture.componentRef.setInput('job', makeJob());
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('.blocking-note')).toBeNull();
  });

  it('shows an empty state without a job', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    await fixture.whenStable();
    expect(fixture.nativeElement.textContent).toContain('Sin reporte todavía');
  });
});
