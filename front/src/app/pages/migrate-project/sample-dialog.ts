import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { MAT_DIALOG_DATA, MatDialog, MatDialogModule, MatDialogRef } from '@angular/material/dialog';
import { MatIconModule } from '@angular/material/icon';
import type { Observable } from 'rxjs';
import { Analytics } from '../../core/analytics';
import { Api } from '../../core/api';
import { type UiError, describeError } from '../../core/errors';
import type { ProjectSample, SourceLanguage, TargetLanguage } from '../../core/models';
import { downloadBlob } from '../../shared/format';
import { SampleCatalog } from '../../shared/sample-catalog';

export interface SampleDialogData {
  samples: readonly ProjectSample[];
  language: SourceLanguage;
  target: TargetLanguage;
}

export function openSampleDialog(dialog: MatDialog, data: SampleDialogData): Observable<ProjectSample | undefined> {
  return dialog
    .open<SampleDialog, SampleDialogData, ProjectSample>(SampleDialog, {
      data,
      autoFocus: 'dialog',
      restoreFocus: true,
      panelClass: 'mg-dialog',
      width: '760px',
      maxWidth: 'calc(100vw - 16px)',
      maxHeight: 'calc(100dvh - 16px)',
    })
    .afterClosed();
}

@Component({
  selector: 'mg-sample-dialog',
  imports: [MatDialogModule, MatIconModule, SampleCatalog],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <header>
      <div>
        <p class="eyebrow">Nuevo proyecto</p>
        <h2 mat-dialog-title>Ejemplos de proyecto</h2>
      </div>
      <button type="button" class="close" mat-dialog-close aria-label="Cerrar">
        <mat-icon>close</mat-icon>
      </button>
    </header>
    <mat-dialog-content>
      @if (error(); as current) {
        <p class="alert" role="alert"><mat-icon aria-hidden="true">error</mat-icon>{{ current.message }}</p>
      }
      <mg-sample-catalog
        [samples]="data.samples"
        [language]="data.language"
        [target]="data.target"
        [downloading]="downloading()"
        (pick)="ref.close($event)"
        (download)="download($event)"
        (github)="analytics.event('ejemplo/github')"
      />
    </mat-dialog-content>
  `,
  styles: `
    :host {
      display: flex;
      flex-direction: column;
      max-height: inherit;
      color: var(--mat-sys-on-surface);
    }

    header {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 16px;
      padding: 24px 24px 16px;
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

    .close:focus-visible {
      outline: 2px solid var(--mg-ink);
      outline-offset: 2px;
    }

    mat-dialog-content.mat-mdc-dialog-content {
      max-height: none;
      padding: 16px 24px 24px;
      color: inherit;
    }

    .alert {
      display: flex;
      align-items: center;
      gap: 8px;
      margin: 0 0 12px;
      color: var(--mat-sys-error);
      font-size: 13px;
    }

    @media (max-width: 480px) {
      header {
        padding: 16px 16px 12px;
      }

      mat-dialog-content.mat-mdc-dialog-content {
        padding: 12px 16px 16px;
      }
    }
  `,
})
export class SampleDialog {
  protected readonly data = inject<SampleDialogData>(MAT_DIALOG_DATA);
  protected readonly ref = inject<MatDialogRef<SampleDialog, ProjectSample>>(MatDialogRef);
  protected readonly analytics = inject(Analytics);
  private readonly api = inject(Api);
  private readonly destroyRef = inject(DestroyRef);

  readonly downloading = signal<string | null>(null);
  readonly error = signal<UiError | null>(null);

  download(sample: ProjectSample): void {
    if (this.downloading()) return;
    this.downloading.set(sample.id);
    this.error.set(null);
    this.analytics.event('ejemplo/descargar');
    this.api
      .downloadProjectSample(sample.id)
      .pipe(takeUntilDestroyed(this.destroyRef))
      .subscribe({
        next: ({ blob, fileName }) => {
          downloadBlob(fileName, blob);
          this.downloading.set(null);
        },
        error: (failure: unknown) => {
          this.error.set(describeError(failure));
          this.downloading.set(null);
        },
      });
  }
}
