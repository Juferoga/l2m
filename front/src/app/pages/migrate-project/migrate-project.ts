import { ChangeDetectionStrategy, Component, DestroyRef, afterNextRender, computed, effect, inject, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormsModule } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatDialog } from '@angular/material/dialog';
import { MatIconModule } from '@angular/material/icon';
import { MatMenuModule } from '@angular/material/menu';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { RouterLink } from '@angular/router';
import { type Subscription, of, switchMap } from 'rxjs';
import { Analytics } from '../../core/analytics';
import { Api, newIdempotencyKey } from '../../core/api';
import { type UiError, describeError } from '../../core/errors';
import { Favicon } from '../../core/favicon';
import { Loading } from '../../core/loading';
import { MigrationDraft } from '../../core/migration-draft';
import { PendingZip } from '../../core/pending-zip';
import {
  DISPLAY_HELP,
  DISPLAY_MODES,
  type ProjectJob,
  type ProjectSample,
  SOURCE_LANGUAGES,
  type SourceLanguage,
  TARGET_LANGUAGES,
  type TargetLanguage,
  isTerminal,
  languageLabel,
  phaseLabel,
  statusLabel,
} from '../../core/models';
import { pollJob } from '../../core/polling';
import { RunState } from '../../core/run-state';
import { isSubmitShortcut, submitShortcut } from '../../core/shortcut';
import { Survey } from '../../core/survey';
import { Telemetry } from '../../core/telemetry';
import { acceptedExtensions, defaultProjectName, validateProject, validateZip } from '../../core/validation';
import { DropZone } from '../../shared/drop-zone';
import { FileBrowser } from '../../shared/file-browser';
import { formatCount, formatMs } from '../../shared/format';
import { FieldHelp } from '../../shared/field-help';
import { MIGRATE_MODES, ModeSwitch } from '../../shared/mode-switch';
import { injectProjectDownload } from '../../shared/project-download';
import { openProjectNameDialog } from '../../shared/project-name-dialog';
import { ProjectStats } from '../../shared/project-stats';
import type { RunPhase } from '../migrate/migrate';

function counted(value: number, one: string, many: string): string {
  return `${formatCount(value)} ${value === 1 ? one : many}`;
}

@Component({
  selector: 'mg-migrate-project',
  imports: [FormsModule, RouterLink, MatButtonModule, MatIconModule, MatMenuModule, MatProgressBarModule, MatTooltipModule, DropZone, FieldHelp, FileBrowser, ModeSwitch, ProjectStats],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './migrate-project.html',
  styleUrls: ['../migrate/migrate.scss', './migrate-project.scss'],
  host: { '(keydown)': 'onKeydown($event)' },
})
export class MigrateProject {
  private readonly api = inject(Api);
  private readonly telemetry = inject(Telemetry);
  private readonly analytics = inject(Analytics);
  private readonly survey = inject(Survey);
  private readonly destroyRef = inject(DestroyRef);
  private readonly dialog = inject(MatDialog);
  private readonly loading = inject(Loading);
  private readonly draft = inject(MigrationDraft).project;
  private run?: Subscription;

  protected readonly modes = MIGRATE_MODES;
  protected readonly sources = SOURCE_LANGUAGES;
  protected readonly targets = TARGET_LANGUAGES;
  protected readonly displayModes = DISPLAY_MODES;
  protected readonly displayHelp = DISPLAY_HELP;
  protected readonly label = languageLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly shortcut = submitShortcut();

  readonly source = this.draft.source;
  readonly target = this.draft.target;
  readonly projectName = this.draft.projectName;
  readonly display = this.draft.display;
  readonly file = this.draft.file;
  readonly sample = this.draft.sample;
  readonly attempted = signal(false);
  readonly project = signal<ProjectJob | null>(null);
  readonly phase = signal<RunPhase>('idle');
  readonly error = signal<UiError | null>(null);

  protected readonly samples = this.api.projectSamples();
  protected readonly sampleList = computed(() => (this.samples.hasValue() ? this.samples.value() : []).filter((sample) => sample.sourceLanguage === this.source()));
  protected readonly ownSamples = computed(() => this.sampleList().filter((sample) => !sample.origen));
  protected readonly repoSamples = computed(() => this.sampleList().filter((sample) => sample.origen));
  protected readonly thirdPartyNote = 'Código de terceros bajo su licencia original; se descarga al construir la imagen, nunca en tiempo de ejecución.';
  protected readonly shortCommit = (commit: string) => commit.slice(0, 7);
  protected readonly countLabel = (sample: ProjectSample) =>
    `${counted(sample.archivos ?? sample.files.length, 'archivo', 'archivos')}${sample.lineas === undefined ? '' : ' · ' + counted(sample.lineas, 'línea', 'líneas')}`;
  protected readonly hint = computed(() => `Máximo 5 MiB · ${acceptedExtensions(this.source())}`);
  protected readonly namePlaceholder = computed(() => {
    const file = this.file();
    return `${file ? defaultProjectName(file.name) : (this.sample()?.id ?? 'cooperativa')} (opcional)`;
  });

  readonly validationErrors = computed(() => {
    const errors = validateProject({
      file: this.file(),
      sampleId: this.sample()?.id ?? null,
      projectName: this.projectName(),
    });
    return this.attempted() ? errors : errors.filter((message) => !message.startsWith('Elige un .zip'));
  });
  readonly busy = computed(() => this.phase() === 'submitting' || this.phase() === 'polling');
  readonly hasInput = computed(() => !!this.file() || !!this.sample());
  protected readonly zip = injectProjectDownload();

  readonly statusLine = computed(() => {
    const project = this.project();
    const phase = this.phase();
    if (phase === 'submitting') return 'Enviando…';
    if (!project) return phase === 'failed' ? 'No se pudo migrar el proyecto' : 'Listo para migrar';
    const parts = [`Proyecto ${project.id}`, `${formatCount(project.metrics?.files ?? project.request.files)} archivos`];
    if (project.metrics?.totalMs !== undefined && isTerminal(project.status)) parts.push(formatMs(project.metrics.totalMs));
    if (project.cacheHit) parts.push('desde caché');
    if (project.status === 'failed' && project.error) parts.push(project.error);
    return parts.join(' · ');
  });

  readonly coverLabel = computed(() => {
    const project = this.project();
    if (!project) {
      const file = this.file();
      const sample = this.sample();
      if (file) return `Subiendo ${file.name}…`;
      return sample ? `Enviando el ejemplo ${sample.id}…` : 'Enviando…';
    }
    const phase = project.events?.at(-1)?.phase;
    const parts = [`Migrando ${project.request.projectName}…`, statusLabel(project.status), `${formatCount(project.metrics?.files ?? project.request.files)} archivos`];
    if (phase) parts.push(phaseLabel(phase));
    return parts.join(' · ');
  });

  constructor() {
    const favicon = inject(Favicon);
    effect(() => {
      const phase = this.phase();
      favicon.set(phase === 'submitting' || phase === 'polling' ? 'busy' : phase === 'done' || phase === 'failed' ? phase : 'idle');
    });
    this.destroyRef.onDestroy(() => {
      this.run?.unsubscribe();
      favicon.set('idle');
    });
    this.destroyRef.onDestroy(inject(RunState).attach(this.busy));
    const pending = inject(PendingZip).take();
    if (pending) {
      this.source.set(pending.sourceLanguage);
      this.target.set(pending.targetLanguage);
      this.file.set(pending.file);
      afterNextRender(() => this.setFile(pending.file));
    }
  }

  setSource(value: SourceLanguage): void {
    this.source.set(value);
    if (this.sample()?.sourceLanguage !== value) this.sample.set(null);
  }

  setFile(file: File | null): void {
    this.file.set(file);
    if (!file) return;
    this.sample.set(null);
    if (!validateZip(file).length) this.askName(file);
  }

  private askName(file: File): void {
    openProjectNameDialog(this.dialog, file)
      .pipe(takeUntilDestroyed(this.destroyRef))
      .subscribe((name) => {
        if (this.file() === file) this.projectName.set(name ?? '');
      });
  }

  selectSample(sample: ProjectSample): void {
    this.source.set(sample.sourceLanguage);
    this.sample.set(sample);
    this.file.set(null);
    this.attempted.set(false);
    this.telemetry.track('project_sample_loaded');
    this.analytics.event(`ejemplo/proyecto/${sample.sourceLanguage}`);
  }

  submit(): void {
    if (this.busy()) return;
    this.attempted.set(true);
    const sample = this.sample();
    const file = this.file();
    if (validateProject({ file, sampleId: sample?.id ?? null, projectName: this.projectName() }).length) {
      this.error.set(null);
      return;
    }
    this.run?.unsubscribe();
    this.error.set(null);
    this.project.set(null);
    this.phase.set('submitting');
    this.telemetry.track('project_submit');
    this.analytics.event(`proyecto/enviar/${this.source()}-${this.target()}`);
    const finish = this.telemetry.stopwatch('project');
    this.run = this.loading
      .track(
        this.api
          .createProject(
            {
              sourceLanguage: this.source(),
              targetLanguage: this.target(),
              projectName: this.projectName(),
              display: this.display(),
              ...(sample ? { sampleId: sample.id } : { file: file ?? undefined }),
            },
            newIdempotencyKey(),
          )
          .pipe(
            switchMap((created) => {
              this.project.set(created);
              if (isTerminal(created.status)) return of(created);
              this.phase.set('polling');
              return pollJob(() => this.api.getProject(created.id));
            }),
          ),
        { label: this.coverLabel, detachable: true },
      )
      .pipe(takeUntilDestroyed(this.destroyRef))
      .subscribe({
        next: (project) => {
          this.project.set(project);
          if (!isTerminal(project.status)) return;
          this.phase.set(project.status === 'done' ? 'done' : 'failed');
          finish(project.status);
          this.analytics.event(`proyecto/terminado/${project.status === 'done' ? 'done' : 'failed'}`);
          if (project.cacheHit) this.analytics.event('proyecto/cache');
          if (project.status === 'done') this.survey.done({ projectId: project.id });
        },
        error: (error: unknown) => {
          this.error.set(describeError(error));
          this.phase.set('failed');
        },
      });
  }

  protected onKeydown(event: KeyboardEvent): void {
    if (!isSubmitShortcut(event)) return;
    event.preventDefault();
    this.submit();
  }
}
