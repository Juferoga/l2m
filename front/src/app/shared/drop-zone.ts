import { ChangeDetectionStrategy, Component, ElementRef, input, model, signal, viewChild } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { formatBytes } from '../core/validation';

@Component({
  selector: 'mg-drop-zone',
  imports: [MatButtonModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (file(); as current) {
      <div class="picked">
        <mat-icon aria-hidden="true">folder_zip</mat-icon>
        <span class="name">{{ current.name }}</span>
        <span class="size">{{ formatBytes(current.size) }}</span>
        <button matButton type="button" (click)="clear()" [disabled]="disabled()">Quitar</button>
      </div>
    } @else {
      <label
        class="zone"
        [class.over]="over()"
        [class.disabled]="disabled()"
        (dragenter)="drag($event, true)"
        (dragover)="drag($event, true)"
        (dragleave)="drag($event, false)"
        (drop)="drop($event)"
      >
        <input #picker class="sr-only" type="file" accept=".zip,application/zip" [disabled]="disabled()" (change)="pick(picker)" />
        <mat-icon aria-hidden="true">upload_file</mat-icon>
        <span class="title">Arrastra un .zip aquí o <u>elige un archivo</u></span>
        <span class="hint">{{ hint() }}</span>
      </label>
    }
  `,
  styleUrl: './drop-zone.scss',
})
export class DropZone {
  readonly file = model<File | null>(null);
  readonly hint = input('Máximo 5 MiB');
  readonly disabled = input(false);

  protected readonly over = signal(false);
  protected readonly formatBytes = formatBytes;
  private readonly picker = viewChild<ElementRef<HTMLInputElement>>('picker');

  protected drag(event: DragEvent, over: boolean): void {
    event.preventDefault();
    if (!this.disabled()) this.over.set(over);
  }

  protected drop(event: DragEvent): void {
    event.preventDefault();
    this.over.set(false);
    const file = event.dataTransfer?.files[0];
    if (file && !this.disabled()) this.file.set(file);
  }

  protected pick(input: HTMLInputElement): void {
    const file = input.files?.[0];
    if (file) this.file.set(file);
    input.value = '';
  }

  protected clear(): void {
    this.file.set(null);
    const picker = this.picker();
    if (picker) picker.nativeElement.value = '';
  }
}
