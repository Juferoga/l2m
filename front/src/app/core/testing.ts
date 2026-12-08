import { HttpTestingController } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Auth, type Me } from './auth';
import type { Job, JobStatus, ProjectJob, Role } from './models';

export async function signInAs(role: Role, user = `${role}@ejemplo.test`, displayName?: string, extra: Partial<Me> = {}): Promise<void> {
  const loading = TestBed.inject(Auth).load();
  TestBed.inject(HttpTestingController)
    .expectOne('/api/me')
    .flush({ user, role, authenticated: true, ...(displayName ? { displayName } : {}), ...extra });
  await loading;
}

export function makeJob(overrides: Partial<Job> = {}, status: JobStatus = 'done'): Job {
  return {
    id: '20261204-1a2b3c4d5e6f7a8b',
    createdAt: '2026-12-04T10:00:00Z',
    updatedAt: '2026-12-04T10:00:01Z',
    startedAt: '2026-12-04T10:00:00Z',
    finishedAt: status === 'done' || status === 'failed' ? '2026-12-04T10:00:01Z' : null,
    status,
    request: { sourceLanguage: 'cobol', targetLanguage: 'java', fileName: 'VALIDA.cbl', codeSha256: 'abc', lines: 6 },
    metrics: {
      totalMs: 3,
      phasesMs: { lex: 0, parse: 1, transform: 1, generate: 1, report: 0 },
      linesIn: 6,
      linesOut: 5,
      statements: 3,
      statementsTranslated: 3,
      rulesApplied: 2,
      warnings: 1,
      coverage: 0.75,
    },
    result:
      status === 'done'
        ? {
            engineVersion: '2.0.0',
            fileName: 'Valida.java',
            code: 'if (amount > 0) {\n}',
            report: {
              rulesApplied: [
                { id: 'COBOL-IF', title: 'IF / ELSE / END-IF a if/else', count: 2, lines: [1, 4] },
                { id: 'COBOL-MOVE', title: 'MOVE a asignación', count: 1, lines: [2] },
              ],
              warnings: [
                { line: 7, code: 'COBOL-GOTO', severity: 'warning', message: 'GO TO sin equivalente directo' },
                { line: 3, code: 'COBOL-ALTER', severity: 'error', message: 'ALTER no soportado' },
              ],
              summary: '3 de 4 sentencias traducidas, 2 reglas, 2 warnings',
            },
          }
        : null,
    error: null,
    traceId: null,
    cacheHit: false,
    ...overrides,
  };
}

export function makeProject(overrides: Partial<ProjectJob> = {}, status: JobStatus = 'done'): ProjectJob {
  const done = status === 'done';
  return {
    id: 'P20261205-1a2b3c4d5e6f7a8b',
    createdAt: '2026-12-05T10:00:00Z',
    updatedAt: '2026-12-05T10:00:02Z',
    startedAt: '2026-12-05T10:00:00Z',
    finishedAt: done || status === 'failed' ? '2026-12-05T10:00:02Z' : null,
    status,
    request: { sourceLanguage: 'cobol', targetLanguage: 'java', projectName: 'cooperativa', files: 3, lines: 52 },
    metrics: { totalMs: 40, files: 3, linesIn: 52, linesOut: 71, statements: 20, statementsTranslated: 19, rulesApplied: 4, warnings: 1, coverage: 0.95 },
    result: done
      ? {
          engineVersion: '3.0.0',
          files: [
            { path: 'pom.xml', content: '<project />' },
            { path: 'src/main/java/app/migrated/Coopmain.java', content: 'package app.migrated;\n\npublic class Coopmain {\n}' },
            { path: 'src/main/java/app/migrated/Calcint.java', content: 'package app.migrated;\n\npublic class Calcint {\n}' },
            { path: 'src/main/java/app/migrated/Socio.java', content: 'package app.migrated;\n\npublic record Socio() {\n}' },
          ],
          entrypoint: 'src/main/java/app/migrated/Coopmain.java',
          report: {
            perFile: [
              {
                path: 'COOPMAIN.cbl',
                output: ['src/main/java/app/migrated/Coopmain.java'],
                statements: 8,
                statementsTranslated: 8,
                coverage: 1,
                rulesApplied: [{ id: 'COBOL-CALL', title: 'CALL a llamada entre módulos', count: 1, lines: [8] }],
                warnings: [],
              },
              {
                path: 'CALCINT.cbl',
                output: ['src/main/java/app/migrated/Calcint.java'],
                statements: 12,
                statementsTranslated: 11,
                coverage: 0.92,
                rulesApplied: [{ id: 'COBOL-COMPUTE', title: 'COMPUTE a expresión', count: 1, lines: [17] }],
                warnings: [{ line: 7, code: 'COBOL-EDITED-PIC', severity: 'warning', message: 'Máscara de edición aproximada' }],
              },
            ],
            rulesApplied: [{ id: 'COBOL-CALL', title: 'CALL a llamada entre módulos', count: 1, lines: [] }],
            warnings: [{ path: 'CALCINT.cbl', line: 7, code: 'COBOL-EDITED-PIC', severity: 'warning', message: 'Máscara de edición aproximada' }],
            graph: {
              nodes: [
                { id: 'COOPMAIN', path: 'COOPMAIN.cbl', kind: 'program' },
                { id: 'CALCINT', path: 'CALCINT.cbl', kind: 'program' },
                { id: 'SOCIO', path: 'copy/SOCIO.cpy', kind: 'copybook' },
              ],
              edges: [
                { from: 'COOPMAIN', to: 'CALCINT', kind: 'call' },
                { from: 'COOPMAIN', to: 'SOCIO', kind: 'copy' },
                { from: 'CALCINT', to: 'SOCIO', kind: 'copy' },
              ],
            },
            ignored: ['LEEME.txt'],
            summary: '3 archivos, 19 de 20 sentencias traducidas, 4 reglas, 1 warnings',
          },
        }
      : null,
    error: status === 'failed' ? 'timeout' : null,
    traceId: null,
    cacheHit: false,
    ...overrides,
  };
}
