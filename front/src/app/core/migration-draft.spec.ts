import { TestBed } from '@angular/core/testing';
import { MigrationDraft } from './migration-draft';

describe('MigrationDraft', () => {
  it('keeps the file and project drafts until it is cleared', () => {
    const draft = TestBed.inject(MigrationDraft);
    draft.file.source.set('delphi');
    draft.file.target.set('python');
    draft.file.code.set('begin end.');
    draft.file.fileName.set('VALIDA.pas');
    draft.project.source.set('delphi');
    draft.project.target.set('python');
    draft.project.projectName.set('cooperativa');
    draft.project.file.set(new File(['PK'], 'coop.zip', { type: 'application/zip' }));
    draft.project.sample.set({ id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa', files: [] });
    expect(TestBed.inject(MigrationDraft).file.code()).toBe('begin end.');

    draft.clear();

    expect(draft.file.source()).toBe('cobol');
    expect(draft.file.target()).toBe('java');
    expect(draft.file.code()).toBe('');
    expect(draft.file.fileName()).toBe('');
    expect(draft.project.source()).toBe('cobol');
    expect(draft.project.target()).toBe('java');
    expect(draft.project.projectName()).toBe('');
    expect(draft.project.file()).toBeNull();
    expect(draft.project.sample()).toBeNull();
  });

  it('never touches the browser storage', () => {
    const local = vi.spyOn(Storage.prototype, 'setItem');
    const draft = TestBed.inject(MigrationDraft);
    draft.file.code.set('IF A > 0');
    draft.project.projectName.set('cooperativa');
    draft.clear();
    expect(local).not.toHaveBeenCalled();
    local.mockRestore();
  });
});
