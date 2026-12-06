import { MatButtonModule } from '@angular/material/button';
import { MatButtonToggleModule } from '@angular/material/button-toggle';
import { MatIconModule } from '@angular/material/icon';
import { moduleMetadata } from '@storybook/angular-vite';
import preview from '../../.storybook/preview';
import { JOB_STATUSES, SOURCE_LANGUAGES, statusLabel } from '../app/core/models';

const meta = preview.meta({
  title: 'Fundamentos/Botones',
  decorators: [moduleMetadata({ imports: [MatButtonModule, MatButtonToggleModule, MatIconModule] })],
});

export const Acciones = meta.story({
  render: () => ({
    template: `
      <div style="display: flex; flex-wrap: wrap; align-items: center; gap: 12px">
        <button matButton="filled" type="button">Migrar</button>
        <button matButton="outlined" type="button"><mat-icon>refresh</mat-icon>Recargar</button>
        <button matButton type="button">Cancelar</button>
        <button matButton="filled" type="button" disabled>Migrar</button>
        <button matButton="outlined" type="button" disabled>Recargar</button>
      </div>
    `,
  }),
});

export const Alternadores = meta.story({
  render: () => ({
    props: {
      statuses: JOB_STATUSES.map((value) => ({ value, label: statusLabel(value) })),
      sources: SOURCE_LANGUAGES,
    },
    template: `
      <div style="display: grid; justify-items: start; gap: 16px">
        <mat-button-toggle-group value="done" aria-label="Filtrar por estado" hideSingleSelectionIndicator>
          <mat-button-toggle [value]="null">Todas</mat-button-toggle>
          @for (option of statuses; track option.value) {
            <mat-button-toggle [value]="option.value">{{ option.label }}</mat-button-toggle>
          }
        </mat-button-toggle-group>
        <mat-button-toggle-group [value]="null" aria-label="Filtrar por lenguaje de origen" hideSingleSelectionIndicator>
          <mat-button-toggle [value]="null">Todos</mat-button-toggle>
          @for (option of sources; track option.value) {
            <mat-button-toggle [value]="option.value">{{ option.label }}</mat-button-toggle>
          }
        </mat-button-toggle-group>
      </div>
    `,
  }),
});

export const Herramientas = meta.story({
  render: () => ({
    template: `
      <div class="pane-head" style="width: 320px; color: var(--mg-code-text)">
        <span class="lang">Java</span>
        <span class="file-name">CalcInt.java</span>
        <span class="tools">
          <button type="button" class="tool" aria-label="Copiar"><mat-icon>content_copy</mat-icon></button>
          <button type="button" class="tool" aria-label="Descargar"><mat-icon>download</mat-icon></button>
          <button type="button" class="tool" aria-label="Limpiar" disabled><mat-icon>delete</mat-icon></button>
        </span>
      </div>
    `,
  }),
});
