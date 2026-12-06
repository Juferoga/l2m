import { ChangeDetectionStrategy, Component, DestroyRef, afterNextRender, computed, inject, signal, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';
import { SOURCE_LANGUAGES, TARGET_LANGUAGES } from '../../core/models';
import { Auth } from '../../core/auth';
import { MAX_CODE_LINES } from '../../core/validation';
import { Brand } from '../../shared/brand';
import { CodeEditor } from '../../shared/code-editor';
import { type TraceSource, injectRuleHref, injectTraceTrack, pinTrace } from '../../shared/editor-trace';
import { ShaderBackdrop } from '../../shared/shader-backdrop';
import { buildTraceIndex } from '../../shared/trace';
import { DEMO_OUTPUT, DEMO_PINNED_LINE, DEMO_REPORT, DEMO_SOURCE } from './trace-demo';

@Component({
  selector: 'mg-landing',
  imports: [RouterLink, Brand, CodeEditor, ShaderBackdrop],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './landing.html',
  styleUrl: './landing.scss',
  host: { '(window:scroll)': 'track()' },
})
export class Landing {
  private readonly auth = inject(Auth);
  protected readonly sources = SOURCE_LANGUAGES;
  protected readonly targets = TARGET_LANGUAGES;
  protected readonly signedIn = computed(() => this.auth.profile() !== null);
  protected readonly home = this.auth.home;
  protected readonly scrolled = signal(scrollY > 8);
  protected readonly demoSource = DEMO_SOURCE;
  protected readonly demoOutput = DEMO_OUTPUT;
  protected readonly demoTrace: TraceSource = { index: buildTraceIndex(DEMO_REPORT), ruleHref: injectRuleHref(), track: injectTraceTrack() };
  private readonly demoEditor = viewChild.required<CodeEditor>('demo');

  protected readonly steps = [
    { tag: 'entrada', title: 'Pega o carga', text: `Un programa de hasta ${MAX_CODE_LINES.toLocaleString('es-CO')} líneas, o uno del catálogo de ejemplos.` },
    { tag: 'análisis', title: 'Entiende', text: 'Se parsea el programa y se reconocen tipos, cálculos, condiciones y salidas.' },
    { tag: 'generación', title: 'Traduce', text: 'Código idiomático en el destino, aplicando las reglas de conversión publicadas.' },
    { tag: 'reporte', title: 'Rinde cuentas', text: 'Cada línea generada apunta a su origen, con advertencias y riesgos.' },
  ];

  protected readonly authorLinks = [
    { label: 'portafolio', handle: 'juferoga.pro', href: 'https://juferoga.pro/?view=visual' },
    { label: 'linkedin', handle: '/in/juferoga', href: 'https://www.linkedin.com/in/juferoga/' },
    { label: 'github', handle: '@Juferoga', href: 'https://github.com/Juferoga' },
  ];

  constructor() {
    const destroyRef = inject(DestroyRef);
    afterNextRender(() => {
      void this.auth.load();
      const view = this.demoEditor().editorView;
      if (!view || !matchMedia('(hover: hover)').matches) return;
      const observer = new IntersectionObserver(
        ([entry]) => {
          if (!entry?.isIntersecting) return;
          observer.disconnect();
          view.dispatch({ effects: pinTrace.of(DEMO_PINNED_LINE) });
        },
        { threshold: 0.6 },
      );
      observer.observe(view.dom);
      destroyRef.onDestroy(() => observer.disconnect());
    });
  }

  protected track(): void {
    this.scrolled.set(scrollY > 8);
  }
}
