import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MAT_DIALOG_DATA, MatDialog, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatIconModule } from '@angular/material/icon';
import type { Observable } from 'rxjs';
import { MAX_PROJECT_NAME, defaultProjectName, formatBytes, validateProjectName } from '../core/validation';

export interface ProjectNameData {
  fileName: string;
  size: number;
}

export function openProjectNameDialog(dialog: MatDialog, file: { name: string; size: number }): Observable<string | undefined> {
  return dialog
    .open<ProjectNameDialog, ProjectNameData, string>(ProjectNameDialog, {
      data: { fileName: file.name, size: file.size },
      autoFocus: 'input',
      restoreFocus: true,
      panelClass: 'mg-dialog',
      width: '460px',
      maxWidth: 'calc(100vw - 32px)',
    })
    .afterClosed();
}

@Component({
  selector: 'mg-project-name-dialog',
  imports: [MatDialogModule, MatButtonModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <form (submit)="accept($event)" novalidate>
      <header>
        <div>
          <p class="eyebrow">Nuevo proyecto</p>
          <h2 mat-dialog-title>Nombra el proyecto</h2>
        </div>
        <button type="button" class="close" (click)="cancel()" aria-label="Cancelar">
          <mat-icon>close</mat-icon>
        </button>
      </header>

      <div class="body">
        <p class="file">
          <mat-icon aria-hidden="true">folder_zip</mat-icon>
          <span class="name">{{ data.fileName }}</span>
          <span class="size">{{ size }}</span>
        </p>
        <label class="field" [class.invalid]="!!error()">
          <span class="field-label">Nombre del proyecto</span>
          <input
            name="projectName"
            [value]="name()"
            (input)="name.set($any($event.target).value)"
            (focus)="$any($event.target).select()"
            [attr.maxlength]="max"
            autocomplete="off"
            spellcheck="false"
            [attr.aria-invalid]="!!error()"
            aria-describedby="project-name-hint"
          />
        </label>
        <p class="hint" id="project-name-hint" [class.error]="!!error()" [attr.role]="error() ? 'alert' : null">
          {{ error() ?? 'Aparece en el historial y en el zip descargado.' }}
        </p>
      </div>

      <footer>
        <button matButton="outlined" type="button" (click)="cancel()">Cancelar</button>
        <button mat-flat-button type="submit" class="accept" [disabled]="!!error()">Usar este nombre</button>
      </footer>
    </form>
  `,
  styles: `
    :host {
      display: block;
      color: var(--mat-sys-on-surface);
    }

    header {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 16px;
      padding: 24px 24px 20px;
      border-bottom: 1px solid var(--mg-ink);
    }

    .eyebrow {
      margin: 0 0 8px;
    }

    h2.mat-mdc-dialog-title {
      margin: 0;
      padding: 0;
      color: var(--mg-ink);
      font: 600 22px/1.1 var(--mat-sys-body-medium-font);
      letter-spacing: -0.02em;
    }

    h2.mat-mdc-dialog-title::before {
      display: none;
    }

    .close {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 32px;
      height: 32px;
      margin: -4px -8px 0 0;
      padding: 0;
      border: 0;
      background: transparent;
      color: var(--mat-sys-on-surface-variant);
      cursor: pointer;
    }

    .close:hover {
      color: var(--mg-ink);
    }

    .body {
      padding: 20px 24px 0;
    }

    .file {
      display: flex;
      align-items: center;
      gap: 8px;
      margin: 0 0 16px;
      color: var(--mat-sys-on-surface-variant);
      font: 12px/1.4 var(--mg-mono);
    }

    .file mat-icon {
      width: 18px;
      height: 18px;
      font-size: 18px;
    }

    .file .name {
      overflow: hidden;
      color: var(--mat-sys-on-surface);
      text-overflow: ellipsis;
      white-space: nowrap;
    }

    .file .size {
      flex: none;
    }

    .field {
      display: grid;
      gap: 4px;
      padding: 10px 12px;
      border: 1px solid var(--mg-ink);
      border-radius: 2px;
    }

    .field:focus-within {
      outline: 2px solid var(--mg-ink);
      outline-offset: -1px;
    }

    .field.invalid {
      border-color: var(--mat-sys-error);
    }

    .field-label {
      color: var(--mat-sys-on-surface-variant);
      font: 500 11px/1.4 var(--mg-mono);
      letter-spacing: 0.04em;
      text-transform: uppercase;
    }

    input {
      width: 100%;
      margin: 0;
      padding: 0;
      border: 0;
      background: transparent;
      color: var(--mat-sys-on-surface);
      font: 500 16px/1.4 var(--mg-mono);
      outline: none;
    }

    .hint {
      min-height: 1.4em;
      margin: 8px 0 0;
      color: var(--mat-sys-on-surface-variant);
      font-size: 12px;
      line-height: 1.4;
    }

    .hint.error {
      color: var(--mat-sys-error);
    }

    footer {
      display: flex;
      flex-wrap: wrap;
      justify-content: flex-end;
      gap: 8px;
      padding: 20px 24px 24px;
    }
  `,
})
export class ProjectNameDialog {
  protected readonly data = inject<ProjectNameData>(MAT_DIALOG_DATA);
  private readonly ref = inject<MatDialogRef<ProjectNameDialog, string>>(MatDialogRef);

  protected readonly max = MAX_PROJECT_NAME;
  protected readonly size = formatBytes(this.data.size);
  readonly name = signal(defaultProjectName(this.data.fileName));
  readonly error = computed(() => validateProjectName(this.name()));

  accept(event?: Event): void {
    event?.preventDefault();
    if (this.error()) return;
    this.ref.close(this.name().trim());
  }

  cancel(): void {
    this.ref.close();
  }
}
