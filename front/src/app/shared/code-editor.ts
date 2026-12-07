import { CSP_NONCE, ChangeDetectionStrategy, Component, DestroyRef, ElementRef, OnInit, effect, inject, input, model, output } from '@angular/core';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { bracketMatching, indentOnInput } from '@codemirror/language';
import { Compartment, EditorState, Prec, StateEffect, StateField } from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  drawSelection,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
  placeholder,
} from '@codemirror/view';
import { type EditorLanguage, languageExtension } from './editor-languages';
import { type TraceSource, pinTrace, traceExtension } from './editor-trace';
import { codeTheme } from './editor-theme';

const flashLine = StateEffect.define<number | null>();
const flashDecoration = Decoration.line({ class: 'cm-flash-line' });

const flashField = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(decorations, transaction) {
    let next = decorations.map(transaction.changes);
    for (const effect of transaction.effects) {
      if (!effect.is(flashLine)) continue;
      const line = effect.value;
      next =
        line === null || line < 1 || line > transaction.state.doc.lines
          ? Decoration.none
          : Decoration.set([flashDecoration.range(transaction.state.doc.line(line).from)]);
    }
    return next;
  },
  provide: (field) => EditorView.decorations.from(field),
});

@Component({
  selector: 'mg-code-editor',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '',
  styles: `
    :host {
      display: block;
      min-height: 0;
      border: 1px solid var(--mg-code-border);
      border-radius: var(--mat-sys-corner-small);
      overflow: hidden;
    }
  `,
  host: { '[attr.data-language]': 'language()' },
})
export class CodeEditor implements OnInit {
  readonly value = model('');
  readonly language = input<EditorLanguage>('text');
  readonly readonly = input(false);
  readonly label = input.required<string>();
  readonly hint = input('');
  readonly trace = input<TraceSource | null>(null);
  readonly wrap = input(false);
  readonly submitted = output<void>();

  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly nonce = inject(CSP_NONCE);
  private readonly languageSlot = new Compartment();
  private readonly readonlySlot = new Compartment();
  private readonly attributesSlot = new Compartment();
  private readonly traceSlot = new Compartment();
  private readonly wrapSlot = new Compartment();
  private view?: EditorView;

  constructor() {
    inject(DestroyRef).onDestroy(() => this.view?.destroy());
    effect(() => this.reconfigure(this.languageSlot, languageExtension(this.language())));
    effect(() => {
      const locked = this.readonly();
      this.reconfigure(this.readonlySlot, [EditorState.readOnly.of(locked), EditorView.editable.of(!locked)]);
    });
    effect(() => this.reconfigure(this.attributesSlot, this.attributes(this.label())));
    effect(() => this.reconfigure(this.traceSlot, this.traceFor(this.trace())));
    effect(() => this.reconfigure(this.wrapSlot, this.wrapFor(this.wrap())));
    effect(() => {
      const next = this.value();
      const view = this.view;
      if (view && view.state.doc.toString() !== next) {
        view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: next }, effects: flashLine.of(null) });
      }
    });
  }

  ngOnInit(): void {
    this.view = new EditorView({
      parent: this.host.nativeElement,
      state: EditorState.create({
        doc: this.value(),
        extensions: [
          lineNumbers(),
          highlightActiveLineGutter(),
          highlightSpecialChars(),
          history(),
          drawSelection(),
          indentOnInput(),
          bracketMatching(),
          highlightActiveLine(),
          placeholder(this.hint()),
          Prec.highest(
            keymap.of([
              {
                key: 'Mod-Enter',
                run: () => {
                  this.submitted.emit();
                  return true;
                },
              },
            ]),
          ),
          keymap.of([...defaultKeymap, ...historyKeymap]),
          EditorView.cspNonce.of(this.nonce ?? ''),
          codeTheme,
          flashField,
          this.languageSlot.of(languageExtension(this.language())),
          this.readonlySlot.of([EditorState.readOnly.of(this.readonly()), EditorView.editable.of(!this.readonly())]),
          this.attributesSlot.of(this.attributes(this.label())),
          this.traceSlot.of(this.traceFor(this.trace())),
          this.wrapSlot.of(this.wrapFor(this.wrap())),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) this.value.set(update.state.doc.toString());
          }),
        ],
      }),
    });
    this.measureInWindow(this.view);
    void document.fonts?.ready.then(() => this.view?.requestMeasure());
  }

  get editorView(): EditorView | undefined {
    return this.view;
  }

  focus(): void {
    this.view?.focus();
  }

  highlightLine(line: number, focus = true): boolean {
    const view = this.view;
    if (!view || line < 1 || line > view.state.doc.lines) return false;
    const target = view.state.doc.line(line);
    view.dispatch({
      effects: [flashLine.of(line), pinTrace.of(line), EditorView.scrollIntoView(target.from, { y: 'center' })],
      selection: { anchor: target.from },
    });
    if (focus) view.focus();
    return true;
  }

  private wrapFor(wrap: boolean) {
    return wrap ? EditorView.lineWrapping : [];
  }

  private traceFor(source: TraceSource | null) {
    return source ? traceExtension(source) : [];
  }

  private measureInWindow(view: EditorView): void {
    view.dom.classList.add('mg-measuring');
    view.requestMeasure({ read: () => null, write: () => view.dom.classList.remove('mg-measuring') });
  }

  private attributes(label: string) {
    return EditorView.contentAttributes.of({ 'aria-label': label });
  }

  private reconfigure(slot: Compartment, extension: Parameters<Compartment['reconfigure']>[0]): void {
    this.view?.dispatch({ effects: slot.reconfigure(extension) });
  }
}
