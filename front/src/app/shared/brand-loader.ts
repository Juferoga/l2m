import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { CYCLE_MS, LEFT, RIGHT, SPIN_MS } from '../core/favicon';
import { Loading } from '../core/loading';

const EASE = '0.37 0 0.63 1';

function line(start: number, target: number): string {
  return `M12 ${start}H24L33 ${target}H52`;
}

const LINES = RIGHT.map((target, index) => {
  const crossed = line(LEFT[index], target);
  return { crossed, values: [crossed, line(target, target), crossed].join(';') };
});

@Component({
  selector: 'mg-brand-loader',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { role: 'status', 'aria-live': 'polite', '[style.--spin]': 'spin' },
  template: `
    @if (loading.visible()) {
      <div class="loader">
        <svg class="mark" viewBox="0 0 64 64" aria-hidden="true">
          <circle class="disc" cx="32" cy="32" r="32" />
          <circle class="ring" cx="32" cy="32" r="28.5" pathLength="100" />
          @for (line of lines; track $index) {
            <path [attr.d]="line.crossed">
              @if (!still) {
                <animate attributeName="d" [attr.values]="line.values" [attr.dur]="cycle" keyTimes="0;0.5;1" calcMode="spline" [attr.keySplines]="splines" repeatCount="indefinite" />
              }
            </path>
          }
        </svg>
        <span>Cargando…</span>
      </div>
    }
  `,
  styles: `
    :host {
      position: fixed;
      inset-block-start: calc(var(--mg-bar) + 12px);
      inset-inline: 0;
      z-index: 1001;
      display: flex;
      justify-content: center;
      pointer-events: none;
    }

    .loader {
      display: inline-flex;
      align-items: center;
      gap: 10px;
      padding: 6px 16px 6px 6px;
      border-radius: 999px;
      background: var(--mg-ink);
      color: var(--mg-paper);
      font: 500 14px/1 var(--mat-sys-body-medium-font);
      box-shadow: 0 6px 24px rgb(0 0 0 / 18%);
      animation: enter 160ms ease-out;
    }

    .mark {
      width: 32px;
      height: 32px;
      fill: none;
    }

    .disc {
      fill: var(--mg-ink);
    }

    .ring {
      stroke: var(--mg-code-accent);
      stroke-width: 5;
      stroke-linecap: round;
      stroke-dasharray: 60 40;
      transform-box: fill-box;
      transform-origin: center;
      animation: spin var(--spin) linear infinite;
    }

    path {
      stroke: var(--mg-paper);
      stroke-width: 4.5;
      stroke-linecap: round;
      stroke-linejoin: round;
    }

    @keyframes spin {
      to {
        transform: rotate(1turn);
      }
    }

    @keyframes enter {
      from {
        opacity: 0;
        transform: translateY(-4px);
      }
    }

    @media (prefers-reduced-motion: reduce) {
      .loader,
      .ring {
        animation: none;
      }
    }
  `,
})
export class BrandLoader {
  protected readonly loading = inject(Loading);
  protected readonly lines = LINES;
  protected readonly cycle = `${CYCLE_MS}ms`;
  protected readonly spin = `${SPIN_MS}ms`;
  protected readonly splines = `${EASE};${EASE}`;
  protected readonly still = matchMedia('(prefers-reduced-motion: reduce)').matches;
}
