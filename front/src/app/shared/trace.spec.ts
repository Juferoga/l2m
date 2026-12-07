import type { AppliedRule, ReportWarning } from '../core/models';
import { renderTrace } from './editor-trace';
import { buildTraceIndex, describeTrace, traceTone } from './trace';

const data: AppliedRule = { id: 'COBOL-DATA', title: 'WORKING-STORAGE a campos tipados', count: 3, lines: [6, 7, 7, 14] };
const move: AppliedRule = { id: 'COBOL-MOVE', title: 'MOVE a asignación', count: 1, lines: [14] };
const info: ReportWarning = { line: 14, code: 'COBOL-LEVEL88', severity: 'info', message: 'CAT-JUNIOR se expande' };
const error: ReportWarning = { line: 14, code: 'COBOL-GOTO', severity: 'error', message: 'GO TO sin traducir' };

describe('buildTraceIndex', () => {
  it('groups rules and warnings by source line', () => {
    const index = buildTraceIndex({ rulesApplied: [data, move], warnings: [info, error] });

    expect([...index.keys()]).toEqual([6, 7, 14]);
    expect(index.get(7)?.rules).toEqual([data]);
    expect(index.get(14)?.rules.map((rule) => rule.id)).toEqual(['COBOL-DATA', 'COBOL-MOVE']);
    expect(index.get(14)?.warnings.map((warning) => warning.severity)).toEqual(['error', 'info']);
    expect(index.get(14)?.tone).toBe('error');
  });

  it('keeps lines that only have warnings and skips invalid line numbers', () => {
    const index = buildTraceIndex({ rulesApplied: [{ ...move, lines: [0, -2, 1.5] }], warnings: [{ ...info, line: 3 }] });

    expect([...index.keys()]).toEqual([3]);
    expect(index.get(3)).toEqual({ line: 3, rules: [], warnings: [{ ...info, line: 3 }], tone: 'info' });
  });

  it('returns an empty index without a report', () => {
    expect(buildTraceIndex(null).size).toBe(0);
  });
});

describe('traceTone', () => {
  it('lets warnings and errors win over rules, but not info', () => {
    expect(traceTone([move], [])).toBe('rule');
    expect(traceTone([move], [info])).toBe('rule');
    expect(traceTone([], [info])).toBe('info');
    expect(traceTone([move], [{ ...info, severity: 'warning' }])).toBe('warning');
    expect(traceTone([move], [info, error])).toBe('error');
    expect(traceTone([move], [error, { ...error, severity: 'blocking' }])).toBe('blocking');
  });
});

describe('describeTrace', () => {
  it('reads the line, its rules and its warnings', () => {
    const trace = buildTraceIndex({ rulesApplied: [move], warnings: [info] }).get(14)!;

    expect(describeTrace(trace)).toBe('Línea 14. COBOL-MOVE, MOVE a asignación (1 vez). Info COBOL-LEVEL88: CAT-JUNIOR se expande');
  });
});

describe('renderTrace', () => {
  it('links every rule to the catalog in a new tab', () => {
    const trace = buildTraceIndex({ rulesApplied: [data, move], warnings: [info] }).get(14)!;
    const dom = renderTrace(trace, (id) => `/reglas?regla=${id}`);
    const links = [...dom.querySelectorAll('a')];

    expect(dom.dataset['tone']).toBe('rule');
    expect(dom.querySelector('.cm-trace-where')?.textContent).toBe('Línea 14 · 2 reglas · 1 pendiente');
    expect(links.map((link) => link.getAttribute('href'))).toEqual(['/reglas?regla=COBOL-DATA', '/reglas?regla=COBOL-MOVE']);
    expect(links.every((link) => link.target === '_blank' && link.rel === 'noopener')).toBe(true);
    expect(dom.querySelector('.cm-trace-warning')?.getAttribute('data-severity')).toBe('info');
    expect(dom.querySelector('.cm-trace-close')).toBeNull();
  });

  it('adds a close button when pinned', () => {
    const trace = buildTraceIndex({ rulesApplied: [move], warnings: [] }).get(14)!;
    let closed = false;
    const dom = renderTrace(trace, (id) => id, () => (closed = true));

    dom.querySelector<HTMLButtonElement>('.cm-trace-close')?.click();

    expect(closed).toBe(true);
  });
});
