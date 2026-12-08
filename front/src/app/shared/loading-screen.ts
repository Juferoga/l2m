import { DOCUMENT } from '@angular/common';
import { ChangeDetectionStrategy, Component, ElementRef, Injector, afterNextRender, computed, effect, inject, linkedSignal, untracked } from '@angular/core';
import { type HeavyLoad, Loading } from '../core/loading';
import { BrandMark } from './brand-mark';
import { ShaderBackdrop } from './shader-backdrop';

const CENTER = 'inset(50% 50% 50% 50%)';
const COMPACT = '(max-width: 900px)';

function labelOf(load: HeavyLoad): string {
  return typeof load.label === 'function' ? load.label() : load.label;
}

@Component({
  selector: 'mg-loading-screen',
  imports: [BrandMark, ShaderBackdrop],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (loading.cover(); as cover) {
      <div class="screen" role="dialog" aria-modal="true" aria-labelledby="carga-marca" aria-describedby="carga-estado" tabindex="-1" [style.--from]="origin()" animate.enter="opening" animate.leave="closing" (keydown)="onKeydown($event)">
        <mg-shader-backdrop [frameMs]="50" />
        <div class="center">
          <mg-brand-mark class="mark" />
          <p class="name" id="carga-marca">Legacy2Modern</p>
          <p class="status" id="carga-estado" role="status" aria-live="polite">{{ label() }}</p>
          @if (cover.detachable) {
            <button type="button" class="away" (click)="loading.release()">Seguir en segundo plano</button>
          }
        </div>
      </div>
    }
  `,
  styles: `
    .screen {
      position: fixed;
      inset: 0;
      z-index: 1002;
      display: grid;
      place-items: center;
      background: var(--mg-ink);
      color: var(--mg-paper);
      clip-path: inset(0);
      outline: none;
    }

    .center {
      position: relative;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 16px;
      max-width: min(560px, 100% - 48px);
      padding: 48px 56px;
      border-radius: 50%;
      background: radial-gradient(closest-side, rgb(14 14 14 / 92%), rgb(14 14 14 / 70%) 70%, transparent);
      text-align: center;
    }

    .mark {
      width: 112px;
      height: 112px;
      margin-bottom: 8px;
    }

    p {
      margin: 0;
    }

    .name {
      font: 600 32px/1.1 var(--mat-sys-body-medium-font);
      letter-spacing: -0.02em;
    }

    .status {
      min-height: 1.4em;
      color: #d6d6d6;
      font: 400 16px/1.4 var(--mat-sys-body-medium-font);
    }

    .away {
      margin-top: 12px;
      padding: 10px 20px;
      border: 1px solid rgb(255 255 255 / 60%);
      border-radius: 999px;
      background: transparent;
      color: var(--mg-paper);
      font: 500 14px/1 var(--mat-sys-body-medium-font);
      cursor: pointer;
    }

    .away:hover {
      background: rgb(255 255 255 / 10%);
    }

    .away:focus-visible {
      outline: 2px solid var(--mg-paper);
      outline-offset: 3px;
    }

    .opening {
      animation: expand 560ms cubic-bezier(0.2, 0, 0, 1);
    }

    .closing {
      animation: expand 420ms cubic-bezier(0.4, 0, 1, 1) reverse;
    }

    @keyframes expand {
      from {
        clip-path: var(--from);
      }

      to {
        clip-path: inset(0);
      }
    }

    @media (prefers-reduced-motion: reduce) {
      .opening,
      .closing {
        animation: none;
      }
    }
  `,
})
export class LoadingScreen {
  protected readonly loading = inject(Loading);
  private readonly document = inject(DOCUMENT);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private returnFocus: HTMLElement | null = null;

  protected readonly label = computed(() => {
    const cover = this.loading.cover();
    return cover ? labelOf(cover) : '';
  });
  protected readonly origin = linkedSignal<boolean, string>({
    source: computed(() => !!this.loading.cover()),
    computation: (open, previous) => (open ? this.measure() : (previous?.value ?? CENTER)),
  });

  constructor() {
    const open = computed(() => !!this.loading.cover());
    effect(() => {
      if (open()) untracked(() => this.trap());
      else untracked(() => this.restore());
    });
  }

  protected onKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape' && this.loading.cover()?.detachable) {
      event.preventDefault();
      this.loading.release();
    } else if (event.key === 'Tab') {
      event.preventDefault();
      this.focusInside();
    }
  }

  private trap(): void {
    const active = this.document.activeElement;
    this.returnFocus = active instanceof HTMLElement && !this.host.nativeElement.contains(active) ? active : null;
    afterNextRender(() => this.focusInside(), { injector: this.injector });
  }

  private focusInside(): void {
    const screen = this.host.nativeElement.querySelector<HTMLElement>('.screen');
    (screen?.querySelector<HTMLElement>('.away') ?? screen)?.focus();
  }

  private restore(): void {
    const target = this.returnFocus;
    this.returnFocus = null;
    if (target?.isConnected) target.focus();
  }

  private measure(): string {
    const side = this.document.querySelector('mg-shell .side');
    if (!side || matchMedia(COMPACT).matches) return CENTER;
    const rect = side.getBoundingClientRect();
    const view = this.document.documentElement;
    return `inset(${rect.top}px ${view.clientWidth - rect.right}px ${view.clientHeight - rect.bottom}px ${rect.left}px)`;
  }
}
