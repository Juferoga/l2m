import { CdkTrapFocus } from '@angular/cdk/a11y';
import { ChangeDetectionStrategy, Component, ElementRef, computed, input, output, viewChild } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';

let nextId = 0;

@Component({
  selector: 'mg-tour-popover',
  imports: [CdkTrapFocus, MatButtonModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section class="card" role="dialog" aria-modal="true" cdkTrapFocus [attr.aria-labelledby]="titleId" [attr.aria-describedby]="textId" [class.centered]="centered()">
      <header class="top">
        <span class="count">Paso {{ position() + 1 }} de {{ total() }}</span>
        <button matButton type="button" class="skip" (click)="skip.emit()">Saltar</button>
      </header>
      <h2 [id]="titleId">{{ heading() }}</h2>
      <p [id]="textId">{{ text() }}</p>
      <div class="progress" aria-hidden="true">
        @for (dot of dots(); track $index) {
          <span [class.on]="dot"></span>
        }
      </div>
      @if (action(); as label) {
        <button matButton="outlined" type="button" class="act" (click)="act.emit()">{{ label }}</button>
      }
      <footer class="actions">
        @if (position() > 0) {
          <button matButton type="button" class="back" (click)="back.emit()">Atrás</button>
        }
        <button #primary matButton="filled" type="button" (click)="next.emit()">{{ last() ? 'Listo' : 'Siguiente' }}</button>
      </footer>
    </section>
  `,
  styleUrl: './tour-popover.scss',
})
export class TourPopover {
  readonly heading = input.required<string>();
  readonly text = input.required<string>();
  readonly position = input(0);
  readonly total = input(1);
  readonly centered = input(false);
  readonly action = input<string | null>(null);

  readonly next = output<void>();
  readonly back = output<void>();
  readonly skip = output<void>();
  readonly act = output<void>();

  protected readonly titleId = `mg-tour-title-${nextId}`;
  protected readonly textId = `mg-tour-text-${nextId++}`;
  protected readonly last = computed(() => this.position() >= this.total() - 1);
  protected readonly dots = computed(() => Array.from({ length: this.total() }, (_, index) => index <= this.position()));

  private readonly primary = viewChild.required('primary', { read: ElementRef });

  focus(): void {
    this.primary().nativeElement.focus();
  }
}
