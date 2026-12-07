import { type MigrationRequest, SOURCE_EXTENSIONS, type SourceLanguage } from './models';

export const MAX_CODE_BYTES = 64 * 1024;
export const MAX_CODE_LINES = 5000;
export const MAX_FILE_NAME = 100;
export const FILE_NAME_PATTERN = /^[A-Za-z0-9._-]+$/;
export const MAX_ZIP_BYTES = 5 * 1024 * 1024;
export const MAX_PROJECT_NAME = 60;
export const PROJECT_NAME_PATTERN = /^[A-Za-z0-9._-]{1,60}$/;
export const HIDDEN_CHARS = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069]/;

export interface CodeStats {
  bytes: number;
  lines: number;
}

export function codeStats(code: string): CodeStats {
  return {
    bytes: new TextEncoder().encode(code).length,
    lines: code.length === 0 ? 0 : code.split(/\r\n|\r|\n/).length,
  };
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MiB`;
}

export function validateRequest(request: Pick<MigrationRequest, 'code' | 'fileName'>): string[] {
  const errors: string[] = [];
  const stats = codeStats(request.code);
  if (request.code.trim().length === 0) errors.push('El código está vacío: pega un programa o carga un ejemplo.');
  if (stats.bytes > MAX_CODE_BYTES) {
    errors.push(`El código pesa ${formatBytes(stats.bytes)}; el máximo es 64 KiB.`);
  }
  if (stats.lines > MAX_CODE_LINES) {
    errors.push(`El código tiene ${stats.lines} líneas; el máximo es ${MAX_CODE_LINES}.`);
  }
  if (HIDDEN_CHARS.test(request.code)) {
    errors.push('El código tiene caracteres invisibles de control o de dirección de texto; bórralos antes de migrar.');
  }
  const fileName = request.fileName?.trim();
  if (fileName) {
    if (fileName.length > MAX_FILE_NAME) errors.push(`El nombre de archivo supera ${MAX_FILE_NAME} caracteres.`);
    if (!FILE_NAME_PATTERN.test(fileName)) {
      errors.push('El nombre de archivo solo admite letras, números, punto, guion y guion bajo.');
    }
  }
  return errors;
}

export interface ProjectDraft {
  file: { name: string; size: number } | null;
  sampleId: string | null;
  projectName: string;
}

export function validateZip(file: { name: string; size: number }): string[] {
  const errors: string[] = [];
  if (!file.name.toLowerCase().endsWith('.zip')) errors.push(`"${file.name}" no es un .zip.`);
  if (file.size === 0) errors.push('El zip está vacío.');
  if (file.size > MAX_ZIP_BYTES) errors.push(`El zip pesa ${formatBytes(file.size)}; el máximo es 5 MiB.`);
  return errors;
}

export function validateProject(draft: ProjectDraft): string[] {
  const errors: string[] = [];
  if (!draft.file && !draft.sampleId) errors.push('Elige un .zip o un proyecto de ejemplo.');
  if (draft.file && !draft.sampleId) errors.push(...validateZip(draft.file));
  const nameError = validateProjectName(draft.projectName);
  if (nameError) errors.push(nameError);
  return errors;
}

export function validateProjectName(value: string): string | null {
  const name = value.trim();
  return name && !PROJECT_NAME_PATTERN.test(name) ? 'El nombre del proyecto admite de 1 a 60 letras, números, punto, guion y guion bajo.' : null;
}

export function defaultProjectName(fileName: string): string {
  const base = fileName.slice(Math.max(fileName.lastIndexOf('/'), fileName.lastIndexOf('\\')) + 1);
  const dot = base.lastIndexOf('.');
  const stem = dot > 0 ? base.slice(0, dot) : base;
  const trim = (value: string) => value.replace(/^[.-]+|[.-]+$/g, '');
  const clean = trim(stem.replace(/[^A-Za-z0-9._-]+/g, '-').replace(/-{2,}/g, '-'));
  return trim(clean.slice(0, MAX_PROJECT_NAME)) || 'proyecto';
}

export function acceptedExtensions(language: SourceLanguage): string {
  return SOURCE_EXTENSIONS[language].join(' ');
}
