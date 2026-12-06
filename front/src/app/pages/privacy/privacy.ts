import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { Analytics, type Blocker } from '../../core/analytics';
import { Brand } from '../../shared/brand';

const STATES: Readonly<Record<Blocker | 'active', { label: string; text: string }>> = {
  active: { label: 'Activa', text: 'Contamos visitas y acciones de forma anónima en este navegador.' },
  optout: { label: 'Apagada', text: 'Pediste no medirte. La preferencia queda guardada en este navegador.' },
  dnt: { label: 'Apagada por el navegador', text: 'Tu navegador envía Do Not Track, así que no cargamos el contador.' },
  gpc: { label: 'Apagada por el navegador', text: 'Tu navegador envía Global Privacy Control, así que no cargamos el contador.' },
  dev: { label: 'Apagada en desarrollo', text: 'Esta versión es de desarrollo y nunca carga el contador.' },
};

@Component({
  selector: 'mg-privacy',
  imports: [RouterLink, Brand],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './privacy.html',
  styleUrl: './privacy.scss',
})
export class Privacy {
  private readonly analytics = inject(Analytics);

  protected readonly optOut = this.analytics.optOut;
  protected readonly blocker = this.analytics.blocker;
  protected readonly state = computed(() => STATES[this.blocker() ?? 'active']);
  protected readonly overridden = computed(() => {
    const blocker = this.blocker();
    return blocker === 'dnt' || blocker === 'gpc' || blocker === 'dev';
  });

  protected toggle(event: Event): void {
    this.analytics.setOptOut((event.target as HTMLInputElement).checked);
  }
}
