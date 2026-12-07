import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import type { Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { tags as t } from '@lezer/highlight';

const code = (token: string) => `var(--mg-code-${token})`;

export const editorTheme = EditorView.theme(
  {
    '&': {
      color: code('text'),
      backgroundColor: code('bg'),
      fontSize: '13px',
      height: '100%',
      maxHeight: 'inherit',
    },
    '&.mg-measuring': { position: 'fixed !important', top: 0, left: 0, visibility: 'hidden' },
    '&.cm-focused': { outline: `2px solid ${code('accent')}`, outlineOffset: '-2px' },
    '.cm-scroller': { fontFamily: 'var(--mg-mono)', lineHeight: '1.6' },
    '.cm-content': { caretColor: code('accent'), padding: '8px 0' },
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: code('accent') },
    '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, ::selection':
      {
        backgroundColor: code('selection'),
      },
    '.cm-gutters': {
      backgroundColor: code('bg'),
      color: code('muted'),
      borderRight: `1px solid ${code('border')}`,
    },
    '.cm-activeLine': { backgroundColor: code('line') },
    '.cm-activeLineGutter': { backgroundColor: code('line'), color: code('text') },
    '.cm-matchingBracket': { backgroundColor: code('selection') },
    '.cm-flash-line': {
      backgroundColor: code('flash'),
      boxShadow: `inset 3px 0 0 ${code('accent')}`,
    },
    '.cm-placeholder': { color: code('muted') },
    '.cm-traced-gutter': { color: code('text'), boxShadow: `inset 2px 0 0 ${code('accent')}` },
    '.cm-traced-gutter.cm-traced-info': { boxShadow: `inset 2px 0 0 ${code('muted')}` },
    '.cm-traced-gutter.cm-traced-warning': { boxShadow: `inset 2px 0 0 ${code('string')}` },
    '.cm-traced-gutter.cm-traced-error': { boxShadow: `inset 2px 0 0 ${code('invalid')}` },
    '.cm-traced-gutter.cm-traced-blocking': { boxShadow: `inset 4px 0 0 ${code('invalid')}` },
    '.cm-traced:hover, .cm-trace-pinned': { backgroundColor: code('flash') },
    '.cm-tooltip.cm-tooltip-hover': { backgroundColor: 'transparent', border: 'none' },
    '.cm-tooltip.cm-trace, .cm-tooltip-hover .cm-trace': {
      '--trace-tone': code('accent'),
      width: 'max-content',
      maxWidth: 'min(340px, calc(100vw - 32px))',
      border: `1px solid ${code('muted')}`,
      borderRadius: '2px',
      backgroundColor: code('line'),
      color: code('text'),
      boxShadow: `inset 0 2px 0 var(--trace-tone), 6px 6px 0 rgb(0 0 0 / 35%)`,
      fontFamily: 'var(--mg-mono)',
      fontSize: '12px',
      lineHeight: '1.5',
    },
    '.cm-trace[data-tone=info]': { '--trace-tone': code('muted') },
    '.cm-trace[data-tone=warning]': { '--trace-tone': code('string') },
    '.cm-trace[data-tone=error], .cm-trace[data-tone=blocking]': { '--trace-tone': code('invalid') },
    '.cm-trace-head': {
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      gap: '12px',
      minHeight: '32px',
      padding: '2px 4px 0 12px',
      borderBottom: `1px solid ${code('border')}`,
      color: code('muted'),
      fontSize: '11px',
      fontWeight: '500',
      letterSpacing: '0.04em',
      textTransform: 'uppercase',
    },
    '.cm-trace-close': {
      width: '26px',
      height: '26px',
      border: '0',
      borderRadius: '2px',
      background: 'transparent',
      color: code('muted'),
      font: '16px/1 var(--mg-mono)',
      cursor: 'pointer',
    },
    '.cm-trace-close:hover': { backgroundColor: code('selection'), color: code('text') },
    '.cm-trace-item': { padding: '10px 12px' },
    '.cm-trace-item + .cm-trace-item': { borderTop: `1px solid ${code('border')}` },
    '.cm-trace-row': { display: 'flex', alignItems: 'baseline', gap: '8px' },
    '.cm-trace-id': { color: code('accent'), fontWeight: '500' },
    '.cm-trace-count': { marginLeft: 'auto', color: code('muted') },
    '.cm-trace-title': { margin: '4px 0 0', font: '13px/1.45 var(--mat-sys-body-medium-font)', color: code('text') },
    '.cm-trace-link': { display: 'inline-block', marginTop: '6px', color: code('accent'), textDecoration: 'none' },
    '.cm-trace-link:hover': { textDecoration: 'underline' },
    '.cm-trace-link:focus-visible, .cm-trace-close:focus-visible': { outline: `2px solid ${code('accent')}`, outlineOffset: '1px' },
    '.cm-trace-severity': {
      display: 'inline-flex',
      alignItems: 'center',
      gap: '6px',
      fontSize: '11px',
      fontWeight: '500',
      textTransform: 'uppercase',
    },
    '.cm-trace-severity::before': { content: '""', width: '6px', height: '6px', backgroundColor: 'currentColor' },
    '.cm-trace-warning[data-severity=info] .cm-trace-severity': { color: code('muted') },
    '.cm-trace-warning[data-severity=warning] .cm-trace-severity': { color: code('string') },
    '.cm-trace-warning[data-severity=error] .cm-trace-severity': { color: code('invalid') },
    '.cm-trace-warning[data-severity=blocking] .cm-trace-severity': { color: code('invalid'), fontWeight: '700' },
  },
  { dark: true },
);

export const highlightStyle = HighlightStyle.define([
  {
    tag: [t.keyword, t.controlKeyword, t.moduleKeyword, t.operatorKeyword, t.definitionKeyword],
    color: code('keyword'),
    fontWeight: '500',
  },
  { tag: [t.string, t.special(t.string), t.regexp], color: code('string') },
  { tag: [t.number, t.bool, t.null, t.atom], color: code('number') },
  { tag: [t.comment, t.lineComment, t.blockComment], color: code('muted'), fontStyle: 'italic' },
  { tag: [t.typeName, t.className, t.namespace], color: code('type') },
  { tag: [t.function(t.variableName), t.function(t.propertyName)], color: code('function') },
  { tag: t.invalid, color: code('invalid') },
]);

export const codeTheme: Extension = [editorTheme, syntaxHighlighting(highlightStyle)];
