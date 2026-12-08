import { Injectable, signal } from '@angular/core';
import type { ProjectSample, SourceLanguage, TargetLanguage } from './models';

@Injectable({ providedIn: 'root' })
export class MigrationDraft {
  readonly file = {
    source: signal<SourceLanguage>('cobol'),
    target: signal<TargetLanguage>('java'),
    code: signal(''),
    fileName: signal(''),
  };

  readonly project = {
    source: signal<SourceLanguage>('cobol'),
    target: signal<TargetLanguage>('java'),
    projectName: signal(''),
    file: signal<File | null>(null),
    sample: signal<ProjectSample | null>(null),
  };

  clear(): void {
    this.file.source.set('cobol');
    this.file.target.set('java');
    this.file.code.set('');
    this.file.fileName.set('');
    this.project.source.set('cobol');
    this.project.target.set('java');
    this.project.projectName.set('');
    this.project.file.set(null);
    this.project.sample.set(null);
  }
}
