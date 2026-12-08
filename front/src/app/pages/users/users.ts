import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, signal, type Signal } from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatPaginatorModule, type PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSnackBar } from '@angular/material/snack-bar';
import { MatTableModule } from '@angular/material/table';
import { MatTooltipModule } from '@angular/material/tooltip';
import { debounceTime, filter, finalize, map, tap } from 'rxjs';
import { Api } from '../../core/api';
import { Auth, ROLES, ROLE_LABELS } from '../../core/auth';
import { USER_NOT_FOUND_MESSAGE, type UiError, describeError } from '../../core/errors';
import { type ActivationGroup, type Role, type User, type UserActivity, type UserTour, shortLanguageLabel } from '../../core/models';
import { CES_KEY, CES_MIN_RESPONSES } from '../../core/survey';
import { TOUR_KEY } from '../../core/tour';
import { formatCount, formatPercent, formatShortDate } from '../../shared/format';
import { CES_HIGH, CES_LOW } from '../../shared/survey-card';

export const SEARCH_DEBOUNCE_MS = 300;

const GROUPS: readonly { group: ActivationGroup; label: string }[] = [
  { group: 'completed', label: 'Completaron' },
  { group: 'skipped', label: 'Saltaron' },
  { group: 'started', label: 'En curso' },
  { group: 'none', label: 'Sin empezar' },
];

export const UNNAMED_USER = 'usuario sin nombre';

export function activityLabel(activity: UserActivity | undefined): string {
  if (!activity) return '—';
  const migrations = formatCount(activity.migrations);
  return activity.projects ? `${migrations} · ${formatCount(activity.projects)} proy.` : migrations;
}

export function failedLabel(failed: number): string {
  return failed === 1 ? '1 fallo' : `${formatCount(failed)} fallos`;
}

export function formatScore(value: number): string {
  return value.toLocaleString('es-CO', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
}

export function formatDay(day: string): string {
  const date = new Date(`${day}T12:00:00`);
  return Number.isNaN(date.getTime()) ? day : date.toLocaleDateString('es-CO', { day: 'numeric', month: 'short', year: 'numeric' });
}

function scoreLabel(score: number): string {
  if (score === 1) return `1 · ${CES_LOW}`;
  if (score === 7) return `7 · ${CES_HIGH}`;
  return String(score);
}

export function tourLabel(tour: UserTour | null | undefined): string {
  switch (tour?.status) {
    case 'completed':
      return 'Completado';
    case 'skipped':
      return 'Saltado';
    case 'started':
      return `En curso · paso ${tour.step + 1}`;
    default:
      return '—';
  }
}

@Component({
  selector: 'mg-users',
  imports: [NgTemplateOutlet, MatIconModule, MatTableModule, MatButtonModule, MatPaginatorModule, MatProgressBarModule, MatTooltipModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './users.html',
  styleUrls: ['../history/history.scss', './users.scss'],
})
export class Users {
  private readonly api = inject(Api);
  private readonly auth = inject(Auth);
  private readonly snackBar = inject(MatSnackBar);

  protected readonly columns = ['user', 'role', 'activity', 'tour', 'createdAt', 'lastSeenAt'];
  protected readonly roles = ROLES;
  protected readonly roleLabels = ROLE_LABELS;
  protected readonly pageSizes = [10, 20, 50];
  protected readonly formatDate = formatShortDate;
  protected readonly activityLabel = activityLabel;
  protected readonly failedLabel = failedLabel;
  protected readonly tourLabel = tourLabel;
  protected readonly byId = (_index: number, user: User) => user.id;
  protected readonly canReveal = computed(() => this.auth.profile()?.revealEmails === true);

  readonly query = signal('');
  readonly pageIndex = signal(0);
  readonly pageSize = signal(20);
  readonly search: Signal<string> = toSignal(
    toObservable(this.query).pipe(
      debounceTime(SEARCH_DEBOUNCE_MS),
      map((value) => value.trim()),
      filter((value) => value !== this.search()),
      tap(() => this.pageIndex.set(0)),
    ),
    { initialValue: '' },
  );

  private readonly list = this.api.users(
    () => this.search(),
    () => ({ index: this.pageIndex(), size: this.pageSize() }),
  );

  protected readonly users = this.list.resource;
  readonly rows = computed(() => (this.users.hasValue() ? this.users.value() : []));
  readonly total = computed(() => Math.max(this.list.total(), this.rows().length));
  readonly saving = signal<ReadonlySet<string>>(new Set());
  readonly revealed = signal<ReadonlyMap<string, string>>(new Map());
  readonly revealing = signal<ReadonlySet<string>>(new Set());
  readonly failure = signal<UiError | null>(null);
  protected readonly error = computed(() => {
    const error = this.users.error();
    return error ? describeError(error) : null;
  });

  protected readonly summary = this.api.tourSummary(TOUR_KEY);
  readonly tourFigures = computed(() => {
    const summary = this.summary.hasValue() ? this.summary.value() : null;
    if (!summary) return null;
    const pending = Math.max(0, summary.started - summary.completed - summary.skipped);
    return {
      version: summary.version,
      users: summary.users,
      started: summary.started,
      figures: [
        { label: 'Completaron', value: summary.completed },
        { label: 'Saltaron', value: summary.skipped },
        { label: 'En curso', value: pending },
        { label: 'Sin empezar', value: Math.max(0, summary.users - summary.started) },
      ],
      activation: GROUPS.map(({ group, label }) => {
        const found = summary.activation.find((item) => item.group === group);
        const users = found?.users ?? 0;
        const success = found?.withSuccess ?? 0;
        return { group, label, users, success, share: users ? success / users : 0, percent: users ? formatPercent(success / users) : '—' };
      }),
      funnel: summary.steps.map(({ step, reached }) => ({ step: step + 1, reached, share: summary.started ? Math.min(1, reached / summary.started) : 0 })),
    };
  });

  protected readonly survey = this.api.surveySummary(CES_KEY);
  readonly cesFigures = computed(() => {
    const summary = this.survey.hasValue() ? this.survey.value() : null;
    if (!summary) return null;
    const { responses, dismissed, score, easy, distribution } = summary;
    const base = { version: summary.version, responses, dismissed, minimum: CES_MIN_RESPONSES };
    if (responses < CES_MIN_RESPONSES || score === null || easy === null || !distribution) return { ...base, enough: false as const };
    const top = Math.max(1, ...distribution);
    return {
      ...base,
      enough: true as const,
      figures: [
        { label: 'Puntaje medio', value: `${formatScore(score)} / 7` },
        { label: 'Fácil (5 a 7)', value: formatPercent(easy) },
        { label: 'Respuestas', value: formatCount(responses) },
        { label: 'Ahora no', value: formatCount(dismissed) },
      ],
      distribution: distribution.map((count, index) => ({ score: index + 1, label: scoreLabel(index + 1), count, share: count / top })),
      pairs: (summary.pairs ?? []).map((pair) => ({
        key: `${pair.source}-${pair.target}`,
        label: `${shortLanguageLabel(pair.source)} → ${shortLanguageLabel(pair.target)}`,
        responses: pair.responses,
        score: formatScore(pair.score),
        share: pair.score / 7,
      })),
      comments: (summary.comments ?? []).map((comment, index) => ({ ...comment, id: index, day: formatDay(comment.on) })),
    };
  });

  protected shownEmail(user: User): string {
    return this.revealed().get(user.id) ?? user.email;
  }

  protected nameOf(user: User): string {
    return user.displayName || UNNAMED_USER;
  }

  hide(user: User): void {
    this.revealed.update((emails) => {
      const next = new Map(emails);
      next.delete(user.id);
      return next;
    });
  }

  async copyEmail(user: User): Promise<void> {
    const email = this.revealed().get(user.id);
    if (!email) return;
    try {
      await navigator.clipboard.writeText(email);
      this.snackBar.open('Correo copiado al portapapeles', 'OK', { duration: 2500 });
    } catch {
      this.snackBar.open('No se pudo copiar: el navegador bloqueó el portapapeles', 'OK', { duration: 4000 });
    }
  }

  protected paginate(event: PageEvent): void {
    this.pageIndex.set(event.pageIndex);
    this.pageSize.set(event.pageSize);
  }

  changeRole(user: User, role: Role): void {
    if (role === user.role || user.pinned) return;
    const previous = user.role;
    this.failure.set(null);
    this.patch(user.id, { role });
    this.saving.update((ids) => new Set(ids).add(user.id));
    this.api
      .setRole(user.id, role)
      .pipe(finalize(() => this.saving.update((ids) => without(ids, user.id))))
      .subscribe({
        next: (updated) => {
          if (updated?.id === user.id) this.patch(user.id, updated);
          if (user.self) void this.auth.refresh();
        },
        error: (error: unknown) => {
          this.patch(user.id, { role: previous });
          this.failure.set(describeError(error, USER_NOT_FOUND_MESSAGE));
        },
      });
  }

  reveal(user: User): void {
    if (!this.canReveal() || this.revealed().has(user.id) || this.revealing().has(user.id)) return;
    this.failure.set(null);
    this.revealing.update((ids) => new Set(ids).add(user.id));
    this.api
      .revealEmail(user.id)
      .pipe(finalize(() => this.revealing.update((ids) => without(ids, user.id))))
      .subscribe({
        next: ({ email }) => this.revealed.update((emails) => new Map(emails).set(user.id, email)),
        error: (error: unknown) => this.failure.set(describeError(error, USER_NOT_FOUND_MESSAGE)),
      });
  }

  private patch(id: string, changes: Partial<User>): void {
    this.users.value.update((users) => users.map((user) => (user.id === id ? { ...user, ...changes } : user)));
  }
}

function without(ids: ReadonlySet<string>, id: string): ReadonlySet<string> {
  const next = new Set(ids);
  next.delete(id);
  return next;
}
