import { LocationStrategy } from '@angular/common';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { type EditorState, type Extension, RangeSet, StateEffect, StateField } from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  GutterMarker,
  type Tooltip,
  closeHoverTooltips,
  gutterLineClass,
  hoverTooltip,
  showTooltip,
} from '@codemirror/view';
import { Analytics } from '../core/analytics';
import { statusLabel } from '../core/models';
import type { LineTrace, TraceIndex, TraceTone } from './trace';

export type TraceAction = 'abrir' | 'catalogo';

export interface TraceSource {
  index: TraceIndex;
  ruleHref: (id: string) => string;
  track?: (action: TraceAction) => void;
}

export function injectRuleHref(): (id: string) => string {
  const router = inject(Router);
  const location = inject(LocationStrategy);
  return (id) => location.prepareExternalUrl(router.serializeUrl(router.createUrlTree(['/reglas'], { queryParams: { regla: id } })));
}

export function injectTraceTrack(): (action: TraceAction) => void {
  const analytics = inject(Analytics);
  return (action) => analytics.event(`trazabilidad/${action}`);
}

export const pinTrace = StateEffect.define<number | null>();

class TracedLineMarker extends GutterMarker {
  override readonly elementClass: string;

  constructor(readonly tone: TraceTone) {
    super();
    this.elementClass = `cm-traced-gutter cm-traced-${tone}`;
  }

  override eq(other: GutterMarker): boolean {
    return other instanceof TracedLineMarker && other.tone === this.tone;
  }
}

const markers: Record<TraceTone, TracedLineMarker> = {
  rule: new TracedLineMarker('rule'),
  info: new TracedLineMarker('info'),
  warning: new TracedLineMarker('warning'),
  error: new TracedLineMarker('error'),
  blocking: new TracedLineMarker('blocking'),
};

const pinnedLine = Decoration.line({ class: 'cm-trace-pinned' });

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

export function renderTrace(trace: LineTrace, ruleHref: (id: string) => string, close?: () => void, track?: (action: TraceAction) => void): HTMLElement {
  const dom = el('div', 'cm-trace');
  dom.dataset['tone'] = trace.tone;
  dom.setAttribute('role', 'tooltip');

  const head = el('div', 'cm-trace-head');
  const parts = [`Línea ${trace.line}`];
  if (trace.rules.length) parts.push(plural(trace.rules.length, 'regla', 'reglas'));
  if (trace.warnings.length) parts.push(plural(trace.warnings.length, 'pendiente', 'pendientes'));
  head.append(el('span', 'cm-trace-where', parts.join(' · ')));
  if (close) {
    const button = el('button', 'cm-trace-close', '×');
    button.type = 'button';
    button.setAttribute('aria-label', 'Cerrar trazabilidad');
    button.addEventListener('click', close);
    head.append(button);
  }
  dom.append(head);

  for (const rule of trace.rules) {
    const item = el('div', 'cm-trace-item');
    const row = el('div', 'cm-trace-row');
    const count = el('span', 'cm-trace-count', `×${rule.count}`);
    count.title = `Aplicada ${plural(rule.count, 'vez', 'veces')} en el programa`;
    row.append(el('span', 'cm-trace-id', rule.id), count);
    const link = el('a', 'cm-trace-link', 'Ver en el catálogo ↗');
    link.href = ruleHref(rule.id);
    link.target = '_blank';
    link.rel = 'noopener';
    link.setAttribute('aria-label', `Ver la regla ${rule.id} en el catálogo, en una pestaña nueva`);
    if (track) link.addEventListener('click', () => track('catalogo'));
    item.append(row, el('p', 'cm-trace-title', rule.title), link);
    dom.append(item);
  }

  for (const warning of trace.warnings) {
    const item = el('div', 'cm-trace-item cm-trace-warning');
    item.dataset['severity'] = warning.severity;
    const row = el('div', 'cm-trace-row');
    row.append(el('span', 'cm-trace-severity', statusLabel(warning.severity)), el('span', 'cm-trace-code', warning.code));
    item.append(row, el('p', 'cm-trace-title', warning.message));
    dom.append(item);
  }

  return dom;
}

function anchor(state: EditorState, number: number): number {
  const line = state.doc.line(number);
  return line.from + (line.text.length - line.text.trimStart().length);
}

function tracedGutter(state: EditorState, index: TraceIndex) {
  const ranges = [...index.values()]
    .filter((trace) => trace.line <= state.doc.lines)
    .map((trace) => markers[trace.tone].range(state.doc.line(trace.line).from));
  return RangeSet.of(ranges);
}

function tracedLines(state: EditorState, index: TraceIndex): DecorationSet {
  const ranges = [...index.values()]
    .filter((trace) => trace.line <= state.doc.lines)
    .map((trace) => Decoration.line({ class: `cm-traced cm-traced-${trace.tone}` }).range(state.doc.line(trace.line).from));
  return Decoration.set(ranges);
}

export function traceExtension({ index, ruleHref, track }: TraceSource): Extension {
  const pinned = StateField.define<number | null>({
    create: () => null,
    update(line, transaction) {
      if (transaction.docChanged) line = null;
      for (const effect of transaction.effects) {
        if (effect.is(pinTrace)) line = effect.value !== null && index.has(effect.value) && effect.value <= transaction.state.doc.lines ? effect.value : null;
      }
      return line;
    },
    provide: (field) => [
      showTooltip.compute([field], (state): Tooltip | null => {
        const line = state.field(field);
        const trace = line === null ? undefined : index.get(line);
        if (!trace) return null;
        return {
          pos: anchor(state, trace.line),
          above: false,
          create: (view) => {
            const dom = renderTrace(trace, ruleHref, () => view.dispatch({ effects: pinTrace.of(null) }), track);
            dom.classList.add('cm-trace-pinned-tip');
            dom.addEventListener('keydown', (event) => {
              if (event.key === 'Escape') view.dispatch({ effects: pinTrace.of(null) });
            });
            return { dom };
          },
        };
      }),
      EditorView.decorations.compute([field], (state) => {
        const line = state.field(field);
        return line === null ? Decoration.none : Decoration.set([pinnedLine.range(state.doc.line(line).from)]);
      }),
    ],
  });

  const lines = StateField.define<DecorationSet>({
    create: (state) => tracedLines(state, index),
    update: (decorations, transaction) => (transaction.docChanged ? tracedLines(transaction.state, index) : decorations),
    provide: (field) => EditorView.decorations.from(field),
  });

  const hover = hoverTooltip(
    (view, pos) => {
      const line = view.state.doc.lineAt(pos);
      const trace = index.get(line.number);
      if (!trace || view.state.field(pinned) === line.number) return null;
      return { pos: anchor(view.state, line.number), end: line.to, above: false, create: () => ({ dom: renderTrace(trace, ruleHref, undefined, track) }) };
    },
    { hoverTime: 220 },
  );

  return [
    pinned,
    lines,
    hover,
    gutterLineClass.compute(['doc'], (state) => tracedGutter(state, index)),
    EditorView.domEventHandlers({
      click(event, view) {
        const pos = view.posAtCoords({ x: event.clientX, y: event.clientY });
        const line = pos === null ? null : view.state.doc.lineAt(pos).number;
        const next = line !== null && index.has(line) ? line : null;
        if (next === view.state.field(pinned)) return false;
        view.dispatch({ effects: [pinTrace.of(next), closeHoverTooltips] });
        if (next !== null) track?.('abrir');
        return false;
      },
    }),
  ];
}
