import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { Loading } from '../core/loading';
import { BrandMark } from './brand-mark';

@Component({
  selector: 'mg-brand-loader',
  imports: [BrandMark],
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { role: 'status', 'aria-live': 'polite' },
  template: `
    @if (loading.visible()) {
      <div class="loader">
        <mg-brand-mark />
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

    @keyframes enter {
      from {
        opacity: 0;
        transform: translateY(-4px);
      }
    }

    @media (prefers-reduced-motion: reduce) {
      .loader {
        animation: none;
      }
    }
  `,
})
export class BrandLoader {
  protected readonly loading = inject(Loading);
}
