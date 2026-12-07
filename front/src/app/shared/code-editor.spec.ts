import { CSP_NONCE, Component, signal, viewChild } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { EditorView } from '@codemirror/view';
import { CodeEditor } from './code-editor';
import type { EditorLanguage } from './editor-languages';

@Component({
  imports: [CodeEditor],
  template: `<mg-code-editor #editor [(value)]="code" [language]="language()" [readonly]="locked()" [wrap]="wrapped()" label="Editor de prueba" (submitted)="submits = submits + 1" />`,
})
class Host {
  readonly code = signal('IF A > 0\n  MOVE 1 TO B\nEND-IF');
  readonly language = signal<EditorLanguage>('cobol');
  readonly locked = signal(false);
  readonly wrapped = signal(false);
  readonly editor = viewChild.required(CodeEditor);
  submits = 0;
}

describe('CodeEditor', () => {
  it('shows the value and syncs edits both ways', async () => {
    const fixture = TestBed.createComponent(Host);
    await fixture.whenStable();
    const host = fixture.componentInstance;
    const view = host.editor().editorView!;
    expect(view.state.doc.lines).toBe(3);
    expect(view.contentDOM.getAttribute('aria-label')).toBe('Editor de prueba');

    view.dispatch({ changes: { from: 0, insert: 'X' } });
    expect(host.code().startsWith('XIF')).toBe(true);

    host.code.set('NEW');
    await fixture.whenStable();
    expect(view.state.doc.toString()).toBe('NEW');
  });

  it('passes the CSP nonce to CodeMirror', async () => {
    TestBed.configureTestingModule({ providers: [{ provide: CSP_NONCE, useValue: 'abc123' }] });
    const fixture = TestBed.createComponent(Host);
    await fixture.whenStable();
    expect(fixture.componentInstance.editor().editorView!.state.facet(EditorView.cspNonce)).toBe('abc123');
  });

  it('becomes read only', async () => {
    const fixture = TestBed.createComponent(Host);
    fixture.componentInstance.locked.set(true);
    await fixture.whenStable();
    expect(fixture.componentInstance.editor().editorView!.state.readOnly).toBe(true);
  });

  it('wraps long lines only when asked', async () => {
    const fixture = TestBed.createComponent(Host);
    await fixture.whenStable();
    const view = fixture.componentInstance.editor().editorView!;
    expect(view.contentDOM.classList.contains('cm-lineWrapping')).toBe(false);

    fixture.componentInstance.wrapped.set(true);
    await fixture.whenStable();
    expect(view.contentDOM.classList.contains('cm-lineWrapping')).toBe(true);
  });

  it('highlights a line and ignores out of range lines', async () => {
    const fixture = TestBed.createComponent(Host);
    await fixture.whenStable();
    const editor = fixture.componentInstance.editor();
    expect(editor.highlightLine(2, false)).toBe(true);
    expect(editor.editorView!.state.selection.main.head).toBe(editor.editorView!.state.doc.line(2).from);
    expect(fixture.nativeElement.querySelectorAll('.cm-flash-line').length).toBe(1);
    expect(editor.highlightLine(99, false)).toBe(false);
  });
});
