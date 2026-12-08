import { Location, NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormsModule } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatTableModule } from '@angular/material/table';
import { MatTabsModule } from '@angular/material/tabs';
import { Router, RouterLink } from '@angular/router';
import { Analytics } from '../../core/analytics';
import { Api, newIdempotencyKey } from '../../core/api';
import { Auth } from '../../core/auth';
import { type UiError, describeError } from '../../core/errors';
import { Loading } from '../../core/loading';
import { type ProjectFileReport, SOURCE_EXTENSIONS, TARGET_LANGUAGES, type TargetLanguage, blockingCount, blockingSummary, isTerminal, languageLabel, ownerLabel, phaseLabel, statusLabel } from '../../core/models';
import { poll } from '../../core/polling';
import { DependencyGraph } from '../../shared/dependency-graph';
import { type FileFocus, FileBrowser } from '../../shared/file-browser';
import { formatDate, formatMs, formatPercent } from '../../shared/format';
import { injectProjectDownload } from '../../shared/project-download';
import { ProjectStats } from '../../shared/project-stats';
import { sortWarnings } from '../../shared/report-panel';

export const PROJECT_REFRESH_MS = 1500;

export const PROJECTS_URL = '/historial/proyectos';

export const PROJECT_TABS = ['Archivos', 'Reporte', 'Dependencias', 'Ignorados', 'Eventos'] as const;

@Component({
  selector: 'mg-project-detail',
  imports: [NgTemplateOutlet, FormsModule, RouterLink, MatButtonModule, MatIconModule, MatProgressBarModule, MatTableModule, MatTabsModule, DependencyGraph, FileBrowser, ProjectStats],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './project-detail.html',
  styleUrl: './project-detail.scss',
})
export class ProjectDetail {
  readonly id = input<string>();
  readonly scope = input<string>();

  private readonly api = inject(Api);
  private readonly router = inject(Router);
  private readonly location = inject(Location);
  private readonly analytics = inject(Analytics);
  private readonly destroyRef = inject(DestroyRef);
  private readonly loading = inject(Loading);
  protected readonly canMigrate = inject(Auth).canMigrate;
  protected readonly resource = this.api.project(() => this.id(), () => this.scope());
  protected readonly project = computed(() => (this.resource.hasValue() ? this.resource.value() : null));
  protected readonly result = computed(() => this.project()?.result ?? null);
  protected readonly report = computed(() => this.result()?.report ?? null);
  protected readonly error = computed(() => {
    const error = this.resource.error();
    return error ? describeError(error) : null;
  });

  protected readonly tab = linkedSignal({ source: this.id, computation: () => 0 });
  protected readonly file = linkedSignal<string | undefined, string | null>({ source: this.id, computation: () => null });
  protected readonly focus = linkedSignal<string | undefined, FileFocus | null>({ source: this.id, computation: () => null });
  protected readonly reportPath = linkedSignal<string | undefined, string | null>({ source: this.id, computation: () => null });
  protected readonly zip = injectProjectDownload();

  protected readonly otherTargets = computed(() => TARGET_LANGUAGES.filter((option) => option.value !== this.project()?.request.targetLanguage));
  readonly remigrateTarget = linkedSignal<TargetLanguage | null>(() => this.otherTargets()[0]?.value ?? null);
  readonly remigrating = signal(false);
  readonly remigrateError = signal<UiError | null>(null);
  protected readonly running = computed(() => {
    const project = this.project();
    return !!project && !isTerminal(project.status);
  });

  protected readonly files = computed(() => this.result()?.files ?? []);
  protected readonly perFile = computed(() => this.report()?.perFile ?? []);
  protected readonly selectedReport = computed<ProjectFileReport | null>(() => this.perFile().find((item) => item.path === this.reportPath()) ?? this.perFile()[0] ?? null);
  protected readonly warnings = computed(() => [...(this.report()?.warnings ?? [])].sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line));
  protected readonly blocking = computed(() => blockingCount(this.report()?.warnings));
  protected readonly blockingSummary = blockingSummary;
  protected readonly fileWarnings = computed(() => sortWarnings(this.selectedReport()?.warnings ?? []));
  protected readonly entrySource = computed(() => {
    const entry = this.result()?.entrypoint;
    return entry ? (this.perFile().find((item) => item.output.includes(entry))?.path ?? null) : null;
  });
  protected readonly extensions = computed(() => SOURCE_EXTENSIONS[this.project()?.request.sourceLanguage ?? 'cobol'].join(' '));

  protected readonly tabs = PROJECT_TABS;
  protected readonly label = languageLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly ownerLabel = ownerLabel;
  protected readonly phaseLabel = phaseLabel;
  protected readonly formatDate = formatDate;
  protected readonly formatMs = formatMs;
  protected readonly formatPercent = formatPercent;
  protected readonly fileColumns = ['path', 'coverage', 'statements', 'rules', 'warnings'];

  constructor() {
    poll(this.resource, PROJECT_REFRESH_MS, () => {
      const project = this.project();
      return !!this.error() || !project || isTerminal(project.status);
    });
  }

  openSource(path: string, line?: number): void {
    const direct = this.files().some((file) => file.path === path);
    const target = direct ? path : this.perFile().find((item) => item.path === path)?.output[0];
    if (!target) return;
    this.file.set(target);
    this.focus.set(direct && line ? { path, line } : null);
    this.tab.set(0);
  }

  protected download(): void {
    const project = this.project();
    if (project) this.zip.download(project, this.scope());
  }

  remigrate(): void {
    const project = this.project();
    const target = this.remigrateTarget();
    if (!project || !target || this.remigrating()) return;
    this.remigrating.set(true);
    this.remigrateError.set(null);
    this.analytics.event(`proyecto/enviar/${project.request.sourceLanguage}-${target}`);
    this.loading
      .track(this.api.remigrateProject(project.id, target, newIdempotencyKey(), this.scope()), { label: `Migrando ${project.request.projectName} a ${languageLabel(target)}…` })
      .pipe(takeUntilDestroyed(this.destroyRef))
      .subscribe({
        next: (created) => {
          this.remigrating.set(false);
          void this.router.navigate([PROJECTS_URL, created.id]);
        },
        error: (error: unknown) => {
          this.remigrating.set(false);
          this.remigrateError.set(describeError(error));
        },
      });
  }

  protected back(): void {
    if (this.router.lastSuccessfulNavigation()?.previousNavigation) this.location.back();
    else void this.router.navigateByUrl(PROJECTS_URL);
  }
}
