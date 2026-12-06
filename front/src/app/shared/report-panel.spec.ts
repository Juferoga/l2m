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
      'advertencias=1',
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
    fixture.componentRef.setInput('job', makeJob());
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
    expect(element.textContent).toContain('Advertencias (2)');
  });

  it('shows an empty state without a job', async () => {
    const fixture = TestBed.createComponent(ReportPanel);
    await fixture.whenStable();
    expect(fixture.nativeElement.textContent).toContain('Sin reporte todavía');
  });
});
