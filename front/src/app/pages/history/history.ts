import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatButtonToggleModule } from '@angular/material/button-toggle';
import { MatPaginatorModule, type PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSortModule, type Sort } from '@angular/material/sort';
import { MatTableModule } from '@angular/material/table';
import { Router, RouterLink } from '@angular/router';
import { Api } from '../../core/api';
import { Auth } from '../../core/auth';
import { describeError } from '../../core/errors';
import { JOB_STATUSES, blockingSummary, type Job, type JobStatus, type Scope, languageLabel, ownerLabel, statusLabel } from '../../core/models';
import { formatMs, formatPercent, formatShortDate } from '../../shared/format';
import { HISTORY_MODES, ModeSwitch } from '../../shared/mode-switch';

export type EmptyState = 'loading' | 'error' | 'filtered' | 'none' | 'start' | 'own';

export type HistoryColumn = 'id' | 'owner' | 'createdAt' | 'languages' | 'status' | 'lines' | 'coverage' | 'warnings' | 'totalMs';

function sortValue(job: Job, column: string): string | number {
  switch (column) {
    case 'createdAt':
      return job.createdAt;
    case 'languages':
      return `${job.request.sourceLanguage}-${job.request.targetLanguage}`;
    case 'status':
      return job.status;
    case 'owner':
      return job.ownerName ?? job.owner ?? '';
    case 'lines':
      return job.metrics?.linesIn ?? job.request.lines ?? 0;
    case 'coverage':
      return job.metrics?.coverage ?? -1;
    case 'warnings':
      return (job.metrics?.blocking ?? 0) * 1_000_000 + (job.metrics?.warnings ?? 0);
    case 'totalMs':
      return job.metrics?.totalMs ?? -1;
    default:
      return job.id;
  }
}

export function sortJobs(jobs: readonly Job[], sort: Sort): Job[] {
  if (!sort.active || sort.direction === '') return [...jobs];
  const factor = sort.direction === 'asc' ? 1 : -1;
  return [...jobs].sort((a, b) => {
    const left = sortValue(a, sort.active);
    const right = sortValue(b, sort.active);
    return (left < right ? -1 : left > right ? 1 : 0) * factor;
  });
}

@Component({
  selector: 'mg-history',
  imports: [RouterLink, MatIconModule, MatTableModule, MatSortModule, MatButtonToggleModule, MatButtonModule, MatPaginatorModule, MatProgressBarModule, ModeSwitch],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './history.html',
  styleUrl: './history.scss',
})
export class History {
  private readonly router = inject(Router);

  protected readonly modes = HISTORY_MODES;
  protected readonly statuses = JOB_STATUSES;
  protected readonly label = languageLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly ownerLabel = ownerLabel;
  protected readonly pageSizes = [10, 20, 50];
  protected readonly formatDate = formatShortDate;
  protected readonly formatMs = formatMs;
  protected readonly formatPercent = formatPercent;
  protected readonly blockingSummary = blockingSummary;

  private readonly auth = inject(Auth);
  protected readonly canSeeAll = this.auth.canSeeAll;

  readonly status = signal<JobStatus | null>(null);
  readonly scope = signal<Scope>('mine');
  protected readonly detailParams = computed(() => (this.scope() === 'all' ? { scope: 'all' } : {}));
  readonly sort = signal<Sort>({ active: 'createdAt', direction: 'desc' });
  readonly pageIndex = signal(0);
  readonly pageSize = signal(20);

  private readonly list = inject(Api).jobs(
    () => this.status(),
    () => ({ index: this.pageIndex(), size: this.pageSize() }),
    () => this.scope(),
  );

  protected readonly jobs = this.list.resource;
  protected readonly server = this.list.server;
  protected readonly error = computed(() => {
    const error = this.jobs.error();
    return error ? describeError(error) : null;
  });
  private readonly loaded = computed(() => (this.jobs.hasValue() ? this.jobs.value() : []));
  readonly rows = computed(() => (this.server() ? this.loaded() : sortJobs(this.loaded(), this.sort())));
  readonly total = computed(() => (this.server() ? this.list.total() : this.rows().length));
  readonly empty = computed<EmptyState>(() => {
    if (this.jobs.isLoading()) return 'loading';
    if (this.error()) return 'error';
    if (this.status()) return 'filtered';
    if (this.scope() === 'all') return 'none';
    if (this.auth.canMigrate()) return 'start';
    return this.canSeeAll() ? 'own' : 'none';
  });
  readonly columns = computed<HistoryColumn[]>(() => [
    'id',
    ...(this.loaded().some((job) => job.owner) ? ['owner' as const] : []),
    'createdAt',
    'languages',
    'status',
    'lines',
    'coverage',
    'warnings',
    'totalMs',
  ]);
  readonly page = computed(() => {
    if (this.server()) return this.rows();
    const start = this.pageIndex() * this.pageSize();
    return this.rows().slice(start, start + this.pageSize());
  });

  protected filter(status: JobStatus | null): void {
    this.status.set(status);
    this.pageIndex.set(0);
  }

  protected changeScope(scope: Scope): void {
    this.scope.set(scope);
    this.pageIndex.set(0);
  }

  protected paginate(event: PageEvent): void {
    this.pageIndex.set(event.pageIndex);
    this.pageSize.set(event.pageSize);
  }

  protected open(job: Job): void {
    void this.router.navigate(['/historial', job.id], { queryParams: this.detailParams() });
  }
}
