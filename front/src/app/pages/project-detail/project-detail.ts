import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatTableModule } from '@angular/material/table';
import { MatTabsModule } from '@angular/material/tabs';
import { RouterLink } from '@angular/router';
import { Analytics } from '../../core/analytics';
import { Api } from '../../core/api';
import { type UiError, describeError } from '../../core/errors';
import { type ProjectFileReport, SOURCE_EXTENSIONS, isTerminal, languageLabel, phaseLabel, statusLabel } from '../../core/models';
import { poll } from '../../core/polling';
import { Telemetry } from '../../core/telemetry';
import { DependencyGraph } from '../../shared/dependency-graph';
import { type FileFocus, FileBrowser } from '../../shared/file-browser';
import { downloadBlob, formatDate, formatMs, formatPercent } from '../../shared/format';
import { ProjectStats } from '../../shared/project-stats';
import { sortWarnings } from '../../shared/report-panel';

export const PROJECT_REFRESH_MS = 1500;

export const PROJECT_TABS = ['Archivos', 'Reporte', 'Dependencias', 'Ignorados', 'Eventos'] as const;

@Component({
  selector: 'mg-project-detail',
  imports: [NgTemplateOutlet, RouterLink, MatButtonModule, MatIconModule, MatProgressBarModule, MatTableModule, MatTabsModule, DependencyGraph, FileBrowser, ProjectStats],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './project-detail.html',
  styleUrl: './project-detail.scss',
})
export class ProjectDetail {
  readonly id = input<string>();
  readonly scope = input<string>();

  private readonly api = inject(Api);
  private readonly telemetry = inject(Telemetry);
  private readonly analytics = inject(Analytics);
  protected readonly resource = this.api.project(() => this.id(), () => this.scope());
  protected readonly project = computed(() => (this.resource.hasValue() ? this.resource.value() : null));
  protected readonly result = computed(() => this.project()?.result ?? null);
  protected readonly report = computed(() => this.result()?.report ?? null);
  protected readonly error = computed(() => {
    const error = this.resource.error();
    return error ? describeError(error) : null;
  });

  protected readonly tab = signal(0);
  protected readonly file = signal<string | null>(null);
  protected readonly focus = signal<FileFocus | null>(null);
  protected readonly reportPath = signal<string | null>(null);
  protected readonly downloading = signal(false);
  protected readonly downloadError = signal<UiError | null>(null);

  protected readonly files = computed(() => this.result()?.files ?? []);
  protected readonly perFile = computed(() => this.report()?.perFile ?? []);
  protected readonly selectedReport = computed<ProjectFileReport | null>(() => this.perFile().find((item) => item.path === this.reportPath()) ?? this.perFile()[0] ?? null);
  protected readonly warnings = computed(() => [...(this.report()?.warnings ?? [])].sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line));
  protected readonly fileWarnings = computed(() => sortWarnings(this.selectedReport()?.warnings ?? []));
  protected readonly entrySource = computed(() => {
    const entry = this.result()?.entrypoint;
    return entry ? (this.perFile().find((item) => item.output.includes(entry))?.path ?? null) : null;
  });
  protected readonly extensions = computed(() => SOURCE_EXTENSIONS[this.project()?.request.sourceLanguage ?? 'cobol'].join(' '));

  protected readonly tabs = PROJECT_TABS;
  protected readonly label = languageLabel;
  protected readonly statusLabel = statusLabel;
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
    if (!project || this.downloading()) return;
    this.downloading.set(true);
    this.downloadError.set(null);
    this.telemetry.track('project_download');
    this.analytics.event('descargar/proyecto');
    this.api.downloadProject(project.id, `${project.request.projectName}-${project.request.targetLanguage}.zip`, this.scope()).subscribe({
      next: ({ blob, fileName }) => {
        downloadBlob(fileName, blob);
        this.downloading.set(false);
      },
      error: (error: unknown) => {
        this.downloadError.set(describeError(error));
        this.downloading.set(false);
      },
    });
  }
}
