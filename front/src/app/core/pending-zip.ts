import { Injectable } from '@angular/core';
import type { SourceLanguage, TargetLanguage } from './models';

export const ZIP_TYPES: readonly string[] = ['application/zip', 'application/x-zip-compressed', 'application/x-zip'];

export interface PendingZipDraft {
  file: File;
  sourceLanguage: SourceLanguage;
  targetLanguage: TargetLanguage;
}

export function isZip(file: { name: string; type: string }): boolean {
  return file.name.toLowerCase().endsWith('.zip') || ZIP_TYPES.includes(file.type);
}

export function droppedZip(event: Event): File | null {
  const files = (event as DragEvent).dataTransfer?.files;
  const file = files?.length ? files[0] : null;
  return file && isZip(file) ? file : null;
}

export function carriesFiles(event: Event): boolean {
  return [...((event as DragEvent).dataTransfer?.types ?? [])].includes('Files');
}

@Injectable({ providedIn: 'root' })
export class PendingZip {
  private draft: PendingZipDraft | null = null;

  put(draft: PendingZipDraft): void {
    this.draft = draft;
  }

  take(): PendingZipDraft | null {
    const draft = this.draft;
    this.draft = null;
    return draft;
  }
}
