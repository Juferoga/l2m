import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, effect, inject, signal, viewChild } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { FormsModule } from '@angular/forms';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatMenuModule } from '@angular/material/menu';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSnackBar } from '@angular/material/snack-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { Router, RouterLink } from '@angular/router';
import { Subscription, switchMap, of } from 'rxjs';
import { Analytics } from '../../core/analytics';
import { Api, newIdempotencyKey } from '../../core/api';
import { type UiError, describeError } from '../../core/errors';
import { Favicon } from '../../core/favicon';
import { MigrationDraft } from '../../core/migration-draft';
import { PendingZip, carriesFiles, droppedZip } from '../../core/pending-zip';
import {
  DISPLAY_HELP,
  DISPLAY_MODES,
  type Job,
  type Sample,
  SOURCE_LANGUAGES,
  type SourceLanguage,
  TARGET_LANGUAGES,
  type TargetLanguage,
  isTerminal,
  languageLabel,
  statusLabel,
} from '../../core/models';
import { pollJob } from '../../core/polling';
import { RunState } from '../../core/run-state';
import { isSubmitShortcut, submitShortcut } from '../../core/shortcut';
import { Survey } from '../../core/survey';
import { Telemetry } from '../../core/telemetry';
import { MAX_CODE_BYTES, MAX_CODE_LINES, codeStats, formatBytes, validateRequest } from '../../core/validation';
import { CodeEditor } from '../../shared/code-editor';
import { type TraceSource, injectRuleHref, injectTraceTrack } from '../../shared/editor-trace';
import { downloadText, formatMs } from '../../shared/format';
import { FieldHelp } from '../../shared/field-help';
import { MIGRATE_MODES, ModeSwitch } from '../../shared/mode-switch';
import { ReportPanel } from '../../shared/report-panel';
import { reportFileName, reportMarkdown } from '../../shared/report-markdown';
import { buildTraceIndex } from '../../shared/trace';

export type RunPhase = 'idle' | 'submitting' | 'polling' | 'done' | 'failed';

@Component({
  selector: 'mg-migrate',
  imports: [
    FormsModule,
    RouterLink,
    MatButtonModule,
    MatIconModule,
    MatMenuModule,
    MatProgressBarModule,
    MatTooltipModule,
    CodeEditor,
    FieldHelp,
    ModeSwitch,
    ReportPanel,
  ],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './migrate.html',
  styleUrl: './migrate.scss',
  host: { '(keydown)': 'onKeydown($event)', '(dragover)': 'onDragOver($event)' },
})
export class Migrate {
  private readonly api = inject(Api);
  private readonly telemetry = inject(Telemetry);
  private readonly analytics = inject(Analytics);
  private readonly survey = inject(Survey);
  private readonly snackBar = inject(MatSnackBar);
  private readonly destroyRef = inject(DestroyRef);
  private readonly router = inject(Router);
  private readonly pendingZip = inject(PendingZip);
  private readonly draft = inject(MigrationDraft).file;
  private run?: Subscription;

  protected readonly modes = MIGRATE_MODES;
  protected readonly sources = SOURCE_LANGUAGES;
  protected readonly targets = TARGET_LANGUAGES;
  protected readonly displayModes = DISPLAY_MODES;
  protected readonly displayHelp = DISPLAY_HELP;
  protected readonly maxBytes = MAX_CODE_BYTES;
  protected readonly maxLines = MAX_CODE_LINES;
  protected readonly label = languageLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly formatBytes = formatBytes;
  protected readonly shortcut = submitShortcut();

  readonly source = this.draft.source;
  readonly target = this.draft.target;
  readonly code = this.draft.code;
  readonly fileName = this.draft.fileName;
  readonly display = this.draft.display;
  readonly attempted = signal(false);
  readonly job = signal<Job | null>(null);
  private readonly submitted = signal('');
  private readonly ruleHref = injectRuleHref();
  private readonly traceTrack = injectTraceTrack();
  readonly phase = signal<RunPhase>('idle');
  readonly error = signal<UiError | null>(null);

  protected readonly samples = this.api.samples();
  protected readonly sampleList = computed<Sample[]>(() => (this.samples.hasValue() ? this.samples.value() : []));
  protected readonly inputEditor = viewChild.required<CodeEditor>('inputEditor');

  readonly stats = computed(() => codeStats(this.code()));
  readonly validationErrors = computed(() => {
    const errors = validateRequest({ code: this.code(), fileName: this.fileName() });
    return this.attempted() ? errors : errors.filter((message) => !message.startsWith('El código está vacío'));
  });
  readonly hasCode = computed(() => this.code().trim().length > 0);
  readonly overLimit = computed(() => this.stats().bytes > MAX_CODE_BYTES || this.stats().lines > MAX_CODE_LINES);
  readonly busy = computed(() => this.phase() === 'submitting' || this.phase() === 'polling');
  readonly output = computed(() => this.job()?.result?.code ?? '');
  readonly outputLanguage = computed<TargetLanguage>(() => this.job()?.request?.targetLanguage ?? this.target());
  readonly outputFileName = computed(() => this.job()?.result?.fileName ?? null);
  protected readonly trace = computed<TraceSource | null>(() => {
    const report = this.job()?.result?.report;
    return report && this.code() === this.submitted() ? { index: buildTraceIndex(report), ruleHref: this.ruleHref, track: this.traceTrack } : null;
  });

  readonly statusLine = computed(() => {
    const job = this.job();
    const phase = this.phase();
    if (phase === 'submitting') return 'Enviando…';
    if (!job) return phase === 'failed' ? 'No se pudo migrar' : 'Listo para migrar';
    const parts = [`Trabajo ${job.id}`];
    if (job.metrics?.totalMs !== undefined && isTerminal(job.status)) parts.push(formatMs(job.metrics.totalMs));
    parts.push(job.cacheHit ? 'desde caché' : 'procesada');
    if (job.status === 'failed' && job.error) parts.push(job.error);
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
    this.destroyRef.onDestroy(inject(RunState).attach(this.busy, () => this.loadFirstSample(), computed(() => this.sampleList().length > 0)));
    const host: HTMLElement = inject(ElementRef).nativeElement;
    const onDrop = (event: Event) => this.onDrop(event);
    host.addEventListener('drop', onDrop, true);
    this.destroyRef.onDestroy(() => host.removeEventListener('drop', onDrop, true));
  }

  openAsProject(file: File): void {
    this.pendingZip.put({ file, sourceLanguage: this.source(), targetLanguage: this.target() });
    void this.router.navigateByUrl('/migrar/proyecto');
  }

  private onDrop(event: Event): void {
    const file = droppedZip(event);
    if (!file) return;
    event.preventDefault();
    event.stopPropagation();
    if (!this.busy()) this.openAsProject(file);
  }

  protected onDragOver(event: Event): void {
    if (carriesFiles(event)) event.preventDefault();
  }

  setSource(value: SourceLanguage): void {
    this.source.set(value);
  }

  loadFirstSample(): boolean {
    const sample = this.sampleList().find((item) => item.sourceLanguage === this.source()) ?? this.sampleList()[0];
    if (!sample || this.busy()) return false;
    this.loadSample(sample);
    return true;
  }

  loadSample(sample: Sample): void {
    this.source.set(sample.sourceLanguage);
    this.code.set(sample.code);
    this.fileName.set('');
    this.attempted.set(false);
    this.telemetry.track('sample_loaded');
    this.analytics.event(`ejemplo/archivo/${sample.sourceLanguage}`);
  }

  clear(): void {
    if (this.busy()) return;
    this.run?.unsubscribe();
    this.code.set('');
    this.fileName.set('');
    this.attempted.set(false);
    this.submitted.set('');
    this.job.set(null);
    this.error.set(null);
    this.phase.set('idle');
  }

  submit(): void {
    if (this.busy()) return;
    this.attempted.set(true);
    const errors = validateRequest({ code: this.code(), fileName: this.fileName() });
    if (errors.length) {
      this.error.set(null);
      return;
    }
    const fileName = this.fileName().trim();
    this.run?.unsubscribe();
    this.error.set(null);
    this.job.set(null);
    this.submitted.set(this.code());
    this.phase.set('submitting');
    this.telemetry.track('migrate_submit');
    this.analytics.event(`migrar/enviar/${this.source()}-${this.target()}`);
    const finish = this.telemetry.stopwatch('migrate');
    this.run = this.api
      .create(
        {
          sourceLanguage: this.source(),
          targetLanguage: this.target(),
          code: this.code(),
          display: this.display(),
          ...(fileName ? { fileName } : {}),
        },
        newIdempotencyKey(),
      )
      .pipe(
        switchMap((created) => {
          this.job.set(created);
          if (isTerminal(created.status) && (created.result || created.status === 'failed')) return of(created);
          this.phase.set('polling');
          return pollJob(() => this.api.get(created.id));
        }),
        takeUntilDestroyed(this.destroyRef),
      )
      .subscribe({
        next: (job) => {
          this.job.set(job);
          if (!isTerminal(job.status)) return;
          this.phase.set(job.status === 'done' ? 'done' : 'failed');
          finish(job.status);
          this.analytics.event(`migrar/terminado/${job.status === 'done' ? 'done' : 'failed'}`);
          if (job.cacheHit) this.analytics.event('migrar/cache');
          if (job.status === 'done') this.survey.done({ jobId: job.id });
        },
        error: (error: unknown) => {
          this.error.set(describeError(error));
          this.phase.set('failed');
        },
      });
  }

  goToLine(line: number): void {
    this.inputEditor().highlightLine(line);
    if (this.trace()?.index.has(line)) this.traceTrack('abrir');
  }

  async copyOutput(): Promise<void> {
    const text = this.output();
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      this.snackBar.open('Código copiado al portapapeles', 'OK', { duration: 2500 });
      this.telemetry.track('copy_output');
      this.analytics.event('copiar-resultado');
    } catch {
      this.snackBar.open('No se pudo copiar: el navegador bloqueó el portapapeles', 'OK', {
        duration: 4000,
      });
    }
  }

  downloadOutput(): void {
    const name = this.outputFileName();
    if (!name || !this.output()) return;
    downloadText(name, this.output());
    this.telemetry.track('download_output');
    this.analytics.event('descargar/archivo');
  }

  downloadReport(): void {
    const job = this.job();
    if (!job?.result) return;
    downloadText(reportFileName(job), reportMarkdown(job));
    this.analytics.event('descargar/reporte');
  }

  async pasteInput(): Promise<void> {
    const editor = this.inputEditor();
    try {
      const text = await navigator.clipboard.readText();
      if (text) this.code.set(text);
    } catch {
      this.snackBar.open('El navegador no dejó leer el portapapeles: pega directamente en el editor.', 'OK', { duration: 4000 });
    }
    editor.focus();
  }

  protected onKeydown(event: KeyboardEvent): void {
    if (!isSubmitShortcut(event)) return;
    event.preventDefault();
    this.submit();
  }
}
