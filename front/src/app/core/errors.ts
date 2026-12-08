import { HttpErrorResponse } from '@angular/common/http';
import type { ErrorResponse } from './models';

export type UiErrorKind =
  | 'offline'
  | 'busy'
  | 'validation'
  | 'too-large'
  | 'rate-limit'
  | 'not-found'
  | 'conflict'
  | 'forbidden'
  | 'unauthenticated'
  | 'server'
  | 'timeout'
  | 'unknown';

export interface UiError {
  kind: UiErrorKind;
  message: string;
  details: string[];
}

export const OFFLINE_MESSAGE = 'API no disponible. Revisa que el backend esté arriba en http://localhost:8080 e intenta de nuevo.';
export const NOT_FOUND_MESSAGE = 'No existe o no pertenece a tu usuario.';
export const USER_NOT_FOUND_MESSAGE = 'El usuario no existe.';
export const SURVEY_TARGET_MESSAGE = 'La migración de la encuesta no existe o no es tuya.';
export const REVEAL_FORBIDDEN_MESSAGE = 'Solo el administrador fijado puede ver correos completos.';

const CONFLICT_MESSAGES: Readonly<Record<string, string>> = {
  idempotency_in_progress: 'La misma solicitud aún se está procesando. Intenta de nuevo en un momento.',
  idempotency_key_reused: 'Esta solicitud ya se envió con otro contenido. Vuelve a enviarla para crear un trabajo nuevo.',
  last_admin: 'No puedes quitar el último administrador.',
  admin_pinned: 'Este administrador está fijo por configuración; su rol no se puede cambiar.',
  survey_not_due: 'Ya respondiste la encuesta hace poco.',
  survey_target_not_done: 'La migración aún no termina; la encuesta se ofrece al terminar.',
};

const CODE_MESSAGES: Readonly<Record<string, string>> = {
  zip_invalid: 'El archivo no es un zip válido o está dañado. No se admiten zip64 ni zips en varios volúmenes.',
  zip_empty: 'El zip no contiene archivos fuente del lenguaje elegido.',
  zip_too_large: 'El zip supera el máximo de 5 MiB.',
  zip_uncompressed_too_large: 'Descomprimido, el proyecto supera 20 MiB.',
  zip_too_many_entries: 'El zip tiene más de 200 entradas.',
  zip_file_too_large: 'Un archivo del zip supera 64 KiB.',
  zip_file_too_many_lines: 'Un archivo del zip supera 5000 líneas.',
  zip_ratio: 'Un archivo del zip tiene una compresión sospechosa.',
  zip_path: 'El zip tiene rutas no permitidas: absolutas, con "..", con "\\", nombres reservados o que terminan en punto o espacio.',
  zip_depth: 'El zip tiene carpetas a más de 8 niveles de profundidad.',
  zip_symlink: 'El zip contiene enlaces simbólicos.',
  zip_encrypted: 'El zip tiene entradas cifradas o con contraseña.',
  zip_duplicate: 'El zip tiene rutas repetidas.',
  zip_control_chars: 'Un archivo del zip contiene caracteres de control no permitidos.',
  zip_bidi: 'Un archivo del zip contiene caracteres de dirección de texto no permitidos.',
  zip_sources_too_large: 'Los archivos fuente superan 8 MiB en total.',
  zip_files_json_too_large: 'El proyecto es demasiado grande para procesarse.',
  sample_not_found: 'El proyecto de ejemplo no existe.',
  invalid_display: 'La salida de DISPLAY debe ser Registro (logger) o Consola (stdout).',
  sample_not_downloadable: 'Ese ejemplo no se puede descargar: solo los de la casa traen .zip.',
};

function busyMessage(retryAfter: string | null): string {
  const seconds = Number(retryAfter);
  return seconds > 0 ? `Hay muchas subidas en proceso. Reintenta en ${seconds} s.` : 'Hay muchas subidas en proceso. Reintenta en unos segundos.';
}

function isErrorResponse(value: unknown): value is ErrorResponse {
  return typeof value === 'object' && value !== null && 'message' in value && typeof (value as ErrorResponse).message === 'string';
}

export function describeError(error: unknown, notFound = NOT_FOUND_MESSAGE): UiError {
  if (error instanceof PollTimeoutError) {
    return { kind: 'timeout', message: error.message, details: [] };
  }
  if (!(error instanceof HttpErrorResponse)) {
    return { kind: 'unknown', message: 'Ocurrió un error inesperado.', details: [] };
  }
  const body = isErrorResponse(error.error) ? error.error : undefined;
  const details = body?.details ?? [];
  const code = typeof body?.error === 'string' ? body.error : '';
  switch (true) {
    case code === 'busy':
      return {
        kind: 'busy',
        message: busyMessage(error.headers?.get('Retry-After') ?? null),
        details: [],
      };
    case code === 'reveal_forbidden':
      return { kind: 'forbidden', message: REVEAL_FORBIDDEN_MESSAGE, details: [] };
    case code === 'survey_target_not_found':
      return { kind: 'not-found', message: SURVEY_TARGET_MESSAGE, details: [] };
    case code in CONFLICT_MESSAGES:
      return { kind: 'conflict', message: CONFLICT_MESSAGES[code], details: [] };
    case code in CODE_MESSAGES:
      return {
        kind: code === 'zip_too_large' ? 'too-large' : 'validation',
        message: CODE_MESSAGES[code],
        details,
      };
    case error.status === 0 || error.status === 502 || error.status === 503 || error.status === 504:
      return { kind: 'offline', message: OFFLINE_MESSAGE, details: [] };
    case error.status === 400:
      return {
        kind: 'validation',
        message: body?.message ?? 'La solicitud no es válida.',
        details,
      };
    case error.status === 401:
      return { kind: 'unauthenticated', message: 'Tu sesión terminó. Vuelve a ingresar.', details: [] };
    case error.status === 403:
      return { kind: 'forbidden', message: 'Tu rol no tiene permiso para esta acción.', details: [] };
    case error.status === 404:
      return { kind: 'not-found', message: notFound, details: [] };
    case error.status === 409:
      return {
        kind: 'conflict',
        message: body?.message ?? 'El proyecto aún no termina; la descarga estará disponible cuando finalice.',
        details,
      };
    case error.status === 413:
      return {
        kind: 'too-large',
        message: 'La solicitud supera el tamaño permitido: 64 KiB para código, 5 MiB para proyectos.',
        details: [],
      };
    case error.status === 429:
      return {
        kind: 'rate-limit',
        message: 'Demasiadas solicitudes seguidas. Espera unos segundos y vuelve a intentar.',
        details: [],
      };
    case error.status >= 500 && !body:
      return { kind: 'offline', message: OFFLINE_MESSAGE, details: [] };
    case error.status >= 500:
      return {
        kind: 'server',
        message: `El servidor falló (${error.status}): ${body?.message ?? 'sin detalle'}.`,
        details,
      };
    default:
      return {
        kind: 'unknown',
        message: body?.message ?? `Respuesta inesperada (${error.status}).`,
        details,
      };
  }
}

export class PollTimeoutError extends Error {
  constructor() {
    super('La migración sigue en proceso después de varios intentos. Revisa el historial más tarde.');
    this.name = 'PollTimeoutError';
  }
}
