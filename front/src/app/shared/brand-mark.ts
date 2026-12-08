import { ChangeDetectionStrategy, Component } from '@angular/core';
import { CYCLE_MS, LEFT, RIGHT, SPIN_MS } from '../core/favicon';

const EASE = '0.37 0 0.63 1';

function line(start: number, target: number): string {
  return `M12 ${start}H24L33 ${target}H52`;
}

const LINES = RIGHT.map((target, index) => {
  const crossed = line(LEFT[index], target);
  return { crossed, values: [crossed, line(target, target), crossed].join(';') };
});

@Component({
  selector: 'mg-brand-mark',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '[style.--spin]': 'spin' },
  template: `
    <svg viewBox="0 0 64 64" aria-hidden="true">
      <circle class="disc" cx="32" cy="32" r="32" />
      <circle class="ring" cx="32" cy="32" r="29.5" pathLength="100" />
      <g class="lines">
        @for (line of lines; track $index) {
          <path [attr.d]="line.crossed">
            @if (!still) {
              <animate attributeName="d" [attr.values]="line.values" [attr.dur]="cycle" keyTimes="0;0.5;1" calcMode="spline" [attr.keySplines]="splines" repeatCount="indefinite" />
            }
          </path>
        }
      </g>
    </svg>
  `,
  styles: `
    :host {
      display: inline-block;
      width: 32px;
      height: 32px;
    }

    svg {
      display: block;
      width: 100%;
      height: 100%;
      fill: none;
    }

    .disc {
      fill: var(--mg-ink);
    }

    .ring {
      stroke: color-mix(in srgb, var(--mg-paper) 85%, transparent);
      stroke-width: 2.5;
      stroke-linecap: round;
      stroke-dasharray: 60 40;
      transform-box: fill-box;
      transform-origin: center;
      animation: spin var(--spin) linear infinite;
    }

    .lines {
      transform: scale(0.72);
      transform-origin: 32px 32px;
    }

    path {
      stroke: var(--mg-paper);
      stroke-width: 6;
      stroke-linecap: round;
      stroke-linejoin: round;
    }

    @keyframes spin {
      to {
        transform: rotate(1turn);
      }
    }

    @media (prefers-reduced-motion: reduce) {
      .ring {
        animation: none;
      }
    }
  `,
})
export class BrandMark {
  protected readonly lines = LINES;
  protected readonly cycle = `${CYCLE_MS}ms`;
  protected readonly spin = `${SPIN_MS}ms`;
  protected readonly splines = `${EASE};${EASE}`;
  protected readonly still = matchMedia('(prefers-reduced-motion: reduce)').matches;
}
