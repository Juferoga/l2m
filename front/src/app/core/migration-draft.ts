import { Injectable, signal } from '@angular/core';
import type { DisplayMode, ProjectSample, SourceLanguage, TargetLanguage } from './models';

@Injectable({ providedIn: 'root' })
export class MigrationDraft {
  readonly file = {
    source: signal<SourceLanguage>('cobol'),
    target: signal<TargetLanguage>('java'),
    code: signal(''),
    fileName: signal(''),
    display: signal<DisplayMode>('logger'),
  };

  readonly project = {
    source: signal<SourceLanguage>('cobol'),
    target: signal<TargetLanguage>('java'),
    projectName: signal(''),
    display: signal<DisplayMode>('logger'),
    file: signal<File | null>(null),
    sample: signal<ProjectSample | null>(null),
  };

  clear(): void {
    this.file.source.set('cobol');
    this.file.target.set('java');
    this.file.code.set('');
    this.file.fileName.set('');
    this.file.display.set('logger');
    this.project.source.set('cobol');
    this.project.target.set('java');
    this.project.projectName.set('');
    this.project.display.set('logger');
    this.project.file.set(null);
    this.project.sample.set(null);
  }
}
