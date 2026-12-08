import { CdkConnectedOverlay, CdkOverlayOrigin, type ConnectedPosition } from '@angular/cdk/overlay';
import { ChangeDetectionStrategy, Component, input, signal } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { MatTooltipModule } from '@angular/material/tooltip';

let nextId = 0;

@Component({
  selector: 'mg-field-help',
  imports: [CdkConnectedOverlay, CdkOverlayOrigin, MatIconModule, MatTooltipModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <button
      type="button"
      class="trigger"
      cdkOverlayOrigin
      #origin="cdkOverlayOrigin"
      [attr.aria-label]="'Ayuda: ' + label()"
      [attr.aria-expanded]="open()"
      [attr.aria-controls]="open() ? panelId : null"
      [matTooltip]="text()"
      [matTooltipDisabled]="open()"
      (click)="toggle($event)"
    >
      <mat-icon aria-hidden="true">info</mat-icon>
    </button>
    <span class="sr-only" [id]="helpId()">{{ text() }}</span>
    <ng-template
      cdkConnectedOverlay
      [cdkConnectedOverlayOrigin]="origin"
      [cdkConnectedOverlayOpen]="open()"
      [cdkConnectedOverlayPositions]="positions"
      cdkConnectedOverlayHasBackdrop
      cdkConnectedOverlayBackdropClass="cdk-overlay-transparent-backdrop"
      (backdropClick)="open.set(false)"
      (overlayKeydown)="onKeydown($event)"
      (detach)="open.set(false)"
    >
      <p class="panel" role="note" [id]="panelId">{{ text() }}</p>
    </ng-template>
  `,
  styles: `
    :host {
      display: inline-flex;
      vertical-align: top;
    }

    .trigger {
      position: relative;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 16px;
      height: 15px;
      margin: 0 0 0 4px;
      padding: 0;
      border: 0;
      border-radius: 50%;
      background: transparent;
      color: var(--mat-sys-on-surface-variant);
      cursor: pointer;
    }

    .trigger::after {
      content: '';
      position: absolute;
      inset: -6px;
    }

    .trigger:hover,
    .trigger[aria-expanded='true'] {
      color: var(--mg-ink);
    }

    .trigger:focus-visible {
      outline: 2px solid var(--mg-ink);
      outline-offset: 1px;
    }

    mat-icon {
      width: 14px;
      height: 14px;
      font-size: 14px;
      line-height: 14px;
    }

    .panel {
      max-width: min(300px, calc(100vw - 32px));
      margin: 0;
      padding: 12px 14px;
      border: 1px solid var(--mg-ink);
      background: var(--mat-sys-surface);
      color: var(--mat-sys-on-surface);
      font: 13px/1.5 var(--mat-sys-body-medium-font);
      text-transform: none;
      letter-spacing: normal;
    }
  `,
})
export class FieldHelp {
  readonly label = input.required<string>();
  readonly text = input.required<string>();
  readonly helpId = input.required<string>();
  readonly open = signal(false);
  protected readonly panelId = `mg-field-help-${nextId++}`;
  protected readonly positions: ConnectedPosition[] = [
    { originX: 'start', originY: 'bottom', overlayX: 'start', overlayY: 'top', offsetY: 8 },
    { originX: 'end', originY: 'bottom', overlayX: 'end', overlayY: 'top', offsetY: 8 },
    { originX: 'start', originY: 'top', overlayX: 'start', overlayY: 'bottom', offsetY: -8 },
  ];

  protected toggle(event: Event): void {
    event.preventDefault();
    this.open.update((value) => !value);
  }

  protected onKeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    this.open.set(false);
  }
}
