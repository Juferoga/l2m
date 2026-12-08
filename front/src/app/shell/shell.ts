import { BreakpointObserver } from '@angular/cdk/layout';
import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, signal } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { MatDialog } from '@angular/material/dialog';
import { MatIconModule } from '@angular/material/icon';
import { MatTooltipModule } from '@angular/material/tooltip';
import { NavigationEnd, Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { filter, map } from 'rxjs';
import { Auth, ROLE_LABELS, initials } from '../core/auth';
import { Survey } from '../core/survey';
import { SystemStatus } from '../core/system-status';
import { pageName } from '../core/telemetry';
import { SCREEN_TOURS, Tour } from '../core/tour';
import { Brand } from '../shared/brand';
import { ShaderBackdrop } from '../shared/shader-backdrop';
import { SurveyCard } from '../shared/survey-card';
import { StatusDialog } from './status-dialog';

const COLLAPSED_KEY = 'mg.sidebar.collapsed';

@Component({
  selector: 'mg-shell',
  imports: [RouterOutlet, RouterLink, RouterLinkActive, Brand, ShaderBackdrop, SurveyCard, MatIconModule, MatTooltipModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './shell.html',
  styleUrl: './shell.scss',
  host: { '[class.collapsed]': 'collapsed()' },
})
export class Shell {
  private readonly auth = inject(Auth);

  protected readonly profile = this.auth.profile;
  protected readonly roles = ROLE_LABELS;
  protected readonly survey = inject(Survey);

  protected readonly links = computed(() =>
    [
      { path: '/migrar', label: 'Migrar', icon: 'swap_horiz', tour: null, show: this.auth.canMigrate() },
      { path: '/historial', label: 'Historial', icon: 'history', tour: 'historial', show: true },
      { path: '/reglas', label: 'Reglas', icon: 'rule', tour: 'reglas', show: true },
      { path: '/metricas', label: 'Métricas', icon: 'bar_chart', tour: 'metricas', show: true },
      { path: '/admin/usuarios', label: 'Usuarios', icon: 'manage_accounts', tour: null, show: this.auth.isAdmin() },
    ].filter((link) => link.show),
  );

  protected readonly compact = toSignal(
    inject(BreakpointObserver)
      .observe('(max-width: 900px)')
      .pipe(map((state) => state.matches)),
    { initialValue: false },
  );

  readonly collapsed = signal(localStorage.getItem(COLLAPSED_KEY) === '1');

  protected readonly home = this.auth.home;
  protected readonly name = this.auth.name;
  protected readonly initials = computed(() => initials(this.name()));

  private readonly status = inject(SystemStatus);
  private readonly dialog = inject(MatDialog);
  private readonly tour = inject(Tour);
  private readonly router = inject(Router);
  private readonly url = toSignal(
    this.router.events.pipe(
      filter((event) => event instanceof NavigationEnd),
      map(() => this.router.url),
    ),
    { initialValue: this.router.url },
  );

  protected readonly helpLabel = computed(() => (pageName(this.url()) in SCREEN_TOURS ? 'Ayuda de esta pantalla' : 'Ver recorrido'));

  protected readonly state = this.status.state;
  protected readonly stateLabel = this.status.label;

  constructor() {
    inject(DestroyRef).onDestroy(this.tour.arm());
  }

  protected help(): void {
    this.tour.help();
  }

  protected openStatus(): void {
    this.dialog.open(StatusDialog, { autoFocus: 'dialog', panelClass: 'mg-dialog', width: '420px', maxWidth: 'calc(100vw - 32px)' });
  }

  protected toggle(): void {
    this.collapsed.update((value) => !value);
    localStorage.setItem(COLLAPSED_KEY, this.collapsed() ? '1' : '0');
  }

  protected signOut(): void {
    this.auth.signOut();
  }
}
