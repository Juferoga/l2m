import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatButtonToggleModule } from '@angular/material/button-toggle';
import { MatIconModule } from '@angular/material/icon';
import { MatPaginatorModule, type PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSortModule, type Sort } from '@angular/material/sort';
import { MatTableModule } from '@angular/material/table';
import { Router, RouterLink } from '@angular/router';
import { Api } from '../../core/api';
import { Auth } from '../../core/auth';
import { describeError } from '../../core/errors';
import { JOB_STATUSES, blockingSummary, type JobStatus, type ProjectJob, type Scope, shortLanguageLabel, ownerLabel, statusLabel } from '../../core/models';
import { formatCount, formatMs, formatPercent, formatShortDate } from '../../shared/format';
import { HISTORY_MODES, ModeSwitch } from '../../shared/mode-switch';
import type { EmptyState } from '../history/history';

export type ProjectColumn = 'id' | 'owner' | 'createdAt' | 'name' | 'languages' | 'status' | 'files' | 'lines' | 'coverage' | 'warnings' | 'totalMs';

function sortValue(project: ProjectJob, column: string): string | number {
  switch (column) {
    case 'createdAt':
      return project.createdAt;
    case 'name':
      return project.request.projectName.toLowerCase();
    case 'languages':
      return `${project.request.sourceLanguage}-${project.request.targetLanguage}`;
    case 'status':
      return project.status;
    case 'owner':
      return project.ownerName ?? project.owner ?? '';
    case 'files':
      return project.metrics?.files ?? project.request.files ?? 0;
    case 'lines':
      return project.metrics?.linesIn ?? project.request.lines ?? 0;
    case 'coverage':
      return project.metrics?.coverage ?? -1;
    case 'warnings':
      return (project.metrics?.blocking ?? 0) * 1_000_000 + (project.metrics?.warnings ?? 0);
    case 'totalMs':
      return project.metrics?.totalMs ?? -1;
    default:
      return project.id;
  }
}

export function shortId(id: string): string {
  return id.includes('-') ? id.slice(id.indexOf('-') + 1) : id;
}

export function sortProjects(projects: readonly ProjectJob[], sort: Sort): ProjectJob[] {
  if (!sort.active || sort.direction === '') return [...projects];
  const factor = sort.direction === 'asc' ? 1 : -1;
  return [...projects].sort((a, b) => {
    const left = sortValue(a, sort.active);
    const right = sortValue(b, sort.active);
    return (left < right ? -1 : left > right ? 1 : 0) * factor;
  });
}

@Component({
  selector: 'mg-project-history',
  imports: [RouterLink, MatIconModule, MatTableModule, MatSortModule, MatButtonToggleModule, MatButtonModule, MatPaginatorModule, MatProgressBarModule, ModeSwitch],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './project-history.html',
  styleUrls: ['../history/history.scss', './project-history.scss'],
})
export class ProjectHistory {
  private readonly router = inject(Router);

  protected readonly modes = HISTORY_MODES;
  protected readonly statuses = JOB_STATUSES;
  protected readonly label = shortLanguageLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly ownerLabel = ownerLabel;
  protected readonly pageSizes = [10, 20, 50];
  protected readonly formatDate = formatShortDate;
  protected readonly formatMs = formatMs;
  protected readonly formatPercent = formatPercent;
  protected readonly blockingSummary = blockingSummary;
  protected readonly formatCount = formatCount;
  protected readonly shortId = shortId;

  private readonly auth = inject(Auth);
  protected readonly canSeeAll = this.auth.canSeeAll;

  readonly status = signal<JobStatus | null>(null);
  readonly scope = signal<Scope>('mine');
  protected readonly detailParams = computed(() => (this.scope() === 'all' ? { scope: 'all' } : {}));
  readonly sort = signal<Sort>({ active: 'createdAt', direction: 'desc' });
  readonly pageIndex = signal(0);
  readonly pageSize = signal(10);

  private readonly list = inject(Api).projects(
    () => this.status(),
    () => ({ index: this.pageIndex(), size: this.pageSize() }),
    () => this.scope(),
  );

  protected readonly projects = this.list.resource;
  protected readonly server = this.list.server;
  protected readonly error = computed(() => {
    const error = this.projects.error();
    return error ? describeError(error) : null;
  });
  private readonly loaded = computed(() => (this.projects.hasValue() ? this.projects.value() : []));
  readonly rows = computed(() => (this.server() ? this.loaded() : sortProjects(this.loaded(), this.sort())));
  readonly total = computed(() => (this.server() ? this.list.total() : this.rows().length));
  readonly empty = computed<EmptyState>(() => {
    if (this.projects.isLoading()) return 'loading';
    if (this.error()) return 'error';
    if (this.status()) return 'filtered';
    if (this.scope() === 'all') return 'none';
    if (this.auth.canMigrate()) return 'start';
    return this.canSeeAll() ? 'own' : 'none';
  });
  readonly columns = computed<ProjectColumn[]>(() => [
    'id',
    ...(this.loaded().some((project) => project.owner) ? ['owner' as const] : []),
    'createdAt',
    'name',
    'languages',
    'status',
    'files',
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

  protected open(project: ProjectJob): void {
    void this.router.navigate(['/historial/proyectos', project.id], { queryParams: this.detailParams() });
  }
}
