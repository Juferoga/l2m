import { makeJob } from '../core/testing';
import { reportFileName, reportMarkdown } from './report-markdown';

describe('reportMarkdown', () => {
  it('lists pending items first with line, code, severity and message, then the rules', () => {
    const text = reportMarkdown(makeJob());
    expect(text).toContain('# Reporte de migración 20261204-1a2b3c4d5e6f7a8b');
    expect(text).toContain('- Origen → destino: COBOL → Java Spring Boot');
    expect(text).toContain('- Archivo: VALIDA.cbl → Valida.java');
    expect(text.indexOf('## Pendientes por revisar (2)')).toBeLessThan(text.indexOf('## Reglas aplicadas (2)'));
    expect(text).toContain('| Línea | Código | Severidad | Mensaje |');
    expect(text).toContain('| 3 | COBOL-ALTER | Error | ALTER no soportado |\n| 7 | COBOL-GOTO | Advertencia | GO TO sin equivalente directo |');
    expect(text).toContain('| COBOL-IF | IF / ELSE / END-IF a if/else | 2 | 1, 4 |');
  });

  it('opens with the blocking summary when the migration has blocking items', () => {
    const job = makeJob();
    const warnings = [{ line: 4, code: 'COBOL-GOTO', severity: 'blocking' as const, message: 'GO TO sin traducir' }, ...job.result!.report.warnings];
    const text = reportMarkdown(makeJob({ result: { ...job.result!, report: { ...job.result!.report, warnings } } }));
    expect(text).toContain('> **La migración tiene 1 pendiente bloqueante: el código generado no se comporta igual al original.**');
    expect(text).toContain('| 4 | COBOL-GOTO | Bloqueante | GO TO sin traducir |\n| 3 | COBOL-ALTER | Error |');
    expect(reportMarkdown(makeJob())).not.toContain('bloqueante');
    const twice = [warnings[0], { ...warnings[0], line: 5 }];
    expect(reportMarkdown(makeJob({ result: { ...job.result!, report: { ...job.result!.report, warnings: twice } } }))).toContain('tiene 2 pendientes bloqueantes');
  });

  it('escapes table separators and says when nothing is pending', () => {
    const job = makeJob();
    const report = { ...job.result!.report, warnings: [], rulesApplied: [{ id: 'R', title: 'a | b', count: 1, lines: [1] }] };
    const text = reportMarkdown(makeJob({ result: { ...job.result!, report } }));
    expect(text).toContain('Sin pendientes: todo se tradujo.');
    expect(text).toContain('| R | a \\| b | 1 | 1 |');
  });

  it('names the file after the generated code', () => {
    expect(reportFileName(makeJob())).toBe('Valida-reporte.md');
  });
});
