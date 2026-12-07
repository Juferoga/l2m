import { DOCUMENT } from '@angular/common';
import {
  CSP_NONCE,
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  InjectionToken,
  afterNextRender,
  effect,
  inject,
  input,
  signal,
  viewChild,
} from '@angular/core';
import type { Config, Data, Layout } from 'plotly.js-basic-dist-min';

export interface PlotlyApi {
  react(element: HTMLElement, data: Data[], layout?: Partial<Layout>, config?: Partial<Config>): Promise<unknown> | unknown;
  purge(element: HTMLElement): void;
  Plots: { resize(element: HTMLElement): Promise<unknown> | unknown };
}

export type PlotlyLoader = () => Promise<PlotlyApi>;

export const PLOTLY_LOADER = new InjectionToken<PlotlyLoader>('PLOTLY_LOADER', {
  providedIn: 'root',
  factory: () => {
    const document = inject(DOCUMENT);
    const nonce = inject(CSP_NONCE);
    return () => {
      plotlyStyleSheet(document, nonce);
      return import('plotly.js-basic-dist-min').then((module) => ((module as { default?: unknown }).default ?? module) as PlotlyApi);
    };
  },
});

export function plotlyStyleSheet(document: Document, nonce: string | null): void {
  if (!nonce || document.getElementById('plotly.js-style-global')) return;
  const style = document.createElement('style');
  style.id = 'plotly.js-style-global';
  style.setAttribute('nonce', nonce);
  document.head.append(style);
}

export const PLOT_CONFIG: Partial<Config> = { displaylogo: false, responsive: false, displayModeBar: false };

export function resolveSysColor(token: string, fallback = ''): string {
  return resolveColor(`--mat-sys-${token}`, fallback);
}

export function resolveColor(variable: string, fallback = ''): string {
  if (typeof document === 'undefined') return fallback;
  const probe = document.createElement('span');
  probe.style.color = `var(${variable})`;
  probe.style.display = 'none';
  document.body.appendChild(probe);
  const value = getComputedStyle(probe).color;
  probe.remove();
  return value && !value.startsWith('var(') ? value : fallback;
}

@Component({
  selector: 'app-plot',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `<div #canvas class="canvas" role="img" [attr.aria-label]="label()"></div>
    @if (failed()) {
      <p class="fallback">No se pudo cargar la gráfica.</p>
    }`,
  styles: `
    :host {
      display: block;
      position: relative;
      min-width: 0;
    }
    .canvas {
      width: 100%;
    }
    .fallback {
      color: var(--mat-sys-error);
      font: var(--mat-sys-body-small);
    }
  `,
})
export class Plot {
  readonly data = input.required<Data[]>();
  readonly layout = input<Partial<Layout>>({});
  readonly config = input<Partial<Config>>({});
  readonly label = input.required<string>();

  readonly api = signal<PlotlyApi | null>(null);
  readonly failed = signal(false);

  private readonly canvas = viewChild.required<ElementRef<HTMLDivElement>>('canvas');

  constructor() {
    const destroyRef = inject(DestroyRef);
    let destroyed = false;
    let observer: ResizeObserver | undefined;

    inject(PLOTLY_LOADER)()
      .then((api) => {
        if (!destroyed) this.api.set(api);
      })
      .catch(() => this.failed.set(true));

    effect(() => {
      const api = this.api();
      if (!api) return;
      void api.react(this.canvas().nativeElement, this.data(), { autosize: true, ...this.layout() }, { ...PLOT_CONFIG, ...this.config() });
    });

    afterNextRender(() => {
      if (typeof ResizeObserver === 'undefined') return;
      const element = this.canvas().nativeElement;
      observer = new ResizeObserver(() => {
        const api = this.api();
        if (api) void api.Plots.resize(element);
      });
      observer.observe(element);
    });

    destroyRef.onDestroy(() => {
      destroyed = true;
      observer?.disconnect();
      this.api()?.purge(this.canvas().nativeElement);
    });
  }
}
