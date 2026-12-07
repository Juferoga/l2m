import { MatIconModule } from '@angular/material/icon';
import { moduleMetadata } from '@storybook/angular-vite';
import preview from '../../.storybook/preview';
import { statusLabel } from '../app/core/models';

const meta = preview.meta({
  title: 'Fundamentos/Estados',
  decorators: [moduleMetadata({ imports: [MatIconModule] })],
});

export const Etiquetas = meta.story({
  render: () => ({
    props: {
      statuses: ['queued', 'running', 'done', 'failed', 'idle', 'submitting', 'polling', 'error', 'warning', 'info'].map((value) => ({
        value,
        label: statusLabel(value),
      })),
    },
    template: `
      <dl style="display: grid; grid-template-columns: 140px 1fr; gap: 10px 16px; margin: 0">
        @for (status of statuses; track status.value) {
          <dt style="font: 12px/1.6 var(--mg-mono); color: var(--mat-sys-on-surface-variant)">{{ status.value }}</dt>
          <dd style="margin: 0"><span class="status" [class]="status.value">{{ status.label }}</span></dd>
        }
      </dl>
    `,
  }),
});

export const Alertas = meta.story({
  render: () => ({
    template: `
      <div style="display: grid; gap: 12px; max-width: 560px">
        <p class="alert" role="alert"><mat-icon aria-hidden="true">block</mat-icon><span>El código supera el límite de 5.000 líneas.</span></p>
        <p class="alert offline" role="alert"><mat-icon aria-hidden="true">cloud_off</mat-icon><span>Sin conexión con la API. Reintentando…</span></p>
      </div>
    `,
  }),
});
