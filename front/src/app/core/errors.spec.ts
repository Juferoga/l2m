import { HttpErrorResponse, HttpHeaders } from '@angular/common/http';
import { OFFLINE_MESSAGE, PollTimeoutError, REVEAL_FORBIDDEN_MESSAGE, SURVEY_TARGET_MESSAGE, USER_NOT_FOUND_MESSAGE, describeError } from './errors';

const http = (status: number, error: unknown = null) => new HttpErrorResponse({ status, error });

describe('describeError', () => {
  it('treats network failures and gateway errors as offline', () => {
    for (const status of [0, 502, 503, 504]) {
      expect(describeError(http(status))).toEqual({ kind: 'offline', message: OFFLINE_MESSAGE, details: [] });
    }
    expect(describeError(http(500, 'Error occurred while trying to proxy')).kind).toBe('offline');
  });

  it('surfaces validation details from the API', () => {
    const result = describeError(http(400, { error: 'validation', message: 'Entrada inválida', details: ['code: vacío'] }));
    expect(result).toEqual({ kind: 'validation', message: 'Entrada inválida', details: ['code: vacío'] });
  });

  it('separates a busy API from an offline one', () => {
    const busy = new HttpErrorResponse({ status: 503, error: { error: 'busy', message: 'ocupado', details: [] }, headers: new HttpHeaders({ 'Retry-After': '7' }) });
    expect(describeError(busy)).toEqual({ kind: 'busy', message: 'Hay muchas subidas en proceso. Reintenta en 7 s.', details: [] });
    expect(describeError(http(503, { error: 'unavailable', message: 'db', details: [] })).kind).toBe('offline');
  });

  it('translates zip rejections and keeps their details', () => {
    const result = describeError(http(400, { error: 'zip_duplicate', message: 'duplicate', details: ['COOPMAIN.cbl: ruta repetida'] }));
    expect(result).toEqual({ kind: 'validation', message: 'El zip tiene rutas repetidas.', details: ['COOPMAIN.cbl: ruta repetida'] });
    expect(describeError(http(413, { error: 'zip_too_large', message: 'x', details: [] })).message).toContain('5 MiB');
  });

  it('explains missing and unfinished resources', () => {
    expect(describeError(http(404)).message).toBe('No existe o no pertenece a tu usuario.');
    expect(describeError(http(409)).kind).toBe('conflict');
  });

  it('explains survey rejections', () => {
    expect(describeError(http(404, { error: 'survey_target_not_found', message: 'x', details: [] }))).toEqual({ kind: 'not-found', message: SURVEY_TARGET_MESSAGE, details: [] });
    expect(describeError(http(409, { error: 'survey_target_not_done', message: 'x', details: [] })).message).toContain('aún no termina');
    expect(describeError(http(409, { error: 'survey_not_due', message: 'x', details: [] })).kind).toBe('conflict');
  });

  it('explains idempotency conflicts', () => {
    const inProgress = describeError(http(409, { error: 'idempotency_in_progress', message: 'x', details: [] }));
    expect(inProgress).toEqual({ kind: 'conflict', message: 'La misma solicitud aún se está procesando. Intenta de nuevo en un momento.', details: [] });
    const reused = describeError(http(422, { error: 'idempotency_key_reused', message: 'x', details: [] }));
    expect(reused.kind).toBe('conflict');
    expect(reused.message).toContain('otro contenido');
  });

  it('explains 413 and 429', () => {
    expect(describeError(http(413)).message).toContain('64 KiB');
    expect(describeError(http(429)).kind).toBe('rate-limit');
  });

  it('keeps server messages for 5xx with a body', () => {
    const result = describeError(http(500, { error: 'internal', message: 'db caída', details: [] }));
    expect(result.kind).toBe('server');
    expect(result.message).toContain('db caída');
  });

  it('handles polling timeouts and unknown errors', () => {
    expect(describeError(new PollTimeoutError()).kind).toBe('timeout');
    expect(describeError(new Error('x')).kind).toBe('unknown');
  });

  it('explains identity and role errors', () => {
    expect(describeError(http(409, { error: 'last_admin', message: 'x', details: [] }))).toEqual({ kind: 'conflict', message: 'No puedes quitar el último administrador.', details: [] });
    expect(describeError(http(409, { error: 'admin_pinned', message: 'x', details: [] })).message).toContain('fijo por configuración');
    expect(describeError(http(403, { error: 'forbidden', message: 'x', details: [] })).kind).toBe('forbidden');
    expect(describeError(http(403, { error: 'reveal_forbidden', message: 'x', details: [] }))).toEqual({ kind: 'forbidden', message: REVEAL_FORBIDDEN_MESSAGE, details: [] });
    expect(describeError(http(401, { error: 'unauthenticated', message: 'x', details: [] })).kind).toBe('unauthenticated');
    expect(describeError(http(404, { error: 'not_found', message: 'x', details: [] }), USER_NOT_FOUND_MESSAGE).message).toBe('El usuario no existe.');
  });
});
