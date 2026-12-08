import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatDialogModule } from '@angular/material/dialog';
import { MatIconModule } from '@angular/material/icon';
import { SystemStatus } from '../core/system-status';

type Tone = 'ok' | 'bad' | 'idle';

interface Check {
  label: string;
  value: string;
  tone: Tone;
}

function service(value: string | boolean | undefined): Pick<Check, 'value' | 'tone'> {
  if (value === true || value === 'ok' || value === 'up') return { value: 'Conectada', tone: 'ok' };
  if (value === false || value === 'down') return { value: 'Sin conexión', tone: 'bad' };
  if (value === undefined) return { value: '—', tone: 'idle' };
  return { value: String(value), tone: 'bad' };
}

function workers(value: number | string | undefined): Pick<Check, 'value' | 'tone'> {
  if (value === undefined) return { value: '—', tone: 'idle' };
  const count = Number(value);
  if (Number.isNaN(count)) return { value: String(value), tone: 'bad' };
  if (count === 0) return { value: 'Ninguno activo', tone: 'bad' };
  return { value: count === 1 ? '1 activo' : `${count} activos`, tone: 'ok' };
}

@Component({
  selector: 'mg-status-dialog',
  imports: [MatDialogModule, MatButtonModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <header>
      <div>
        <p class="eyebrow">Estado del sistema</p>
        <h2 mat-dialog-title><span class="dot" [class]="status.state()"></span>{{ status.label() }}</h2>
      </div>
      <button type="button" class="close" mat-dialog-close aria-label="Cerrar">
        <mat-icon>close</mat-icon>
      </button>
    </header>

    <dl>
      @for (check of checks(); track check.label) {
        <div class="check">
          <dt>{{ check.label }}</dt>
          <dd [class]="check.tone">{{ check.value }}</dd>
        </div>
      }
    </dl>

    <footer>
      <span class="when">{{ checkedAt() }}</span>
      <button mat-stroked-button type="button" (click)="status.refresh()" [disabled]="status.health.isLoading()">
        <mat-icon>refresh</mat-icon>
        Verificar ahora
      </button>
    </footer>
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
      display: flex;
      align-items: center;
      gap: 10px;
      margin: 0;
      padding: 0;
      color: var(--mg-ink);
      font: 600 22px/1.1 var(--mat-sys-body-medium-font);
      letter-spacing: -0.02em;
    }

    h2.mat-mdc-dialog-title::before {
      display: none;
    }

    .dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      background: #8a9198;
    }

    .dot.ok {
      background: #3fb37f;
    }

    .dot.degraded {
      background: #d3a64b;
    }

    .dot.down {
      background: #e5534b;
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

    dl {
      margin: 0;
      padding: 0 24px;
    }

    .check {
      display: flex;
      align-items: baseline;
      justify-content: space-between;
      gap: 16px;
      padding: 14px 0;
      border-bottom: 1px solid var(--mat-sys-outline-variant);
    }

    dt {
      font: 500 11px/1 var(--mg-mono);
      letter-spacing: 0.08em;
      text-transform: uppercase;
      color: var(--mat-sys-on-surface-variant);
    }

    dd {
      margin: 0;
      font: 500 14px/1.2 var(--mat-sys-body-medium-font);
    }

    dd.ok {
      color: var(--mg-success);
    }

    dd.bad {
      color: var(--mat-sys-error);
    }

    dd.idle {
      color: var(--mat-sys-on-surface-variant);
    }

    footer {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
      padding: 20px 24px 24px;
    }

    footer button {
      flex: none;
      white-space: nowrap;
    }

    .when {
      color: var(--mat-sys-on-surface-variant);
      font: 12px/1.4 var(--mg-mono);
    }
  `,
})
export class StatusDialog {
  protected readonly status = inject(SystemStatus);

  protected readonly checks = computed<Check[]>(() => {
    const health = this.status.health.hasValue() ? this.status.health.value() : undefined;
    const state = this.status.state();
    return [
      {
        label: 'API',
        value: { checking: 'Verificando', ok: 'En línea', degraded: 'Degradada', down: 'Sin respuesta' }[state],
        tone: state === 'ok' ? 'ok' : state === 'checking' ? 'idle' : 'bad',
      },
      { label: 'Base de datos', ...service(state === 'down' ? undefined : health?.db) },
      { label: 'Caché', ...service(state === 'down' ? undefined : health?.cache) },
      { label: 'Workers', ...workers(state === 'down' ? undefined : health?.workers) },
    ];
  });

  protected readonly checkedAt = computed(() => {
    const at = this.status.checkedAt();
    if (!at) return 'Sin verificar';
    const time = at.toLocaleTimeString('es-CO', { hour: '2-digit', minute: '2-digit', second: '2-digit', hourCycle: 'h23' });
    return `Verificado ${time}`;
  });
}
