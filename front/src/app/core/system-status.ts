import { Injectable, computed, effect, inject, signal } from '@angular/core';
import { Api } from './api';
import { poll } from './polling';

export const HEALTH_REFRESH_MS = 15000;

export type ApiState = 'checking' | 'ok' | 'degraded' | 'down';

const STATE_LABELS: Record<ApiState, string> = {
  checking: 'Verificando API',
  ok: 'API en línea',
  degraded: 'API degradada',
  down: 'API no disponible',
};

@Injectable({ providedIn: 'root' })
export class SystemStatus {
  readonly health = inject(Api).health();
  readonly checkedAt = signal<Date | null>(null);

  readonly state = computed<ApiState>(() => {
    if (this.health.error()) return 'down';
    if (!this.health.hasValue()) return 'checking';
    return this.health.value().status === 'ok' ? 'ok' : 'degraded';
  });

  readonly label = computed(() => STATE_LABELS[this.state()]);

  constructor() {
    poll(this.health, HEALTH_REFRESH_MS);
    effect(() => {
      if (!this.health.isLoading()) this.checkedAt.set(new Date());
    });
  }

  refresh(): void {
    this.health.reload();
  }
}
