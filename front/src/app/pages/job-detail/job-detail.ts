import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, signal, viewChild } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatSnackBar } from '@angular/material/snack-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { RouterLink } from '@angular/router';
import { Analytics } from '../../core/analytics';
import { Api } from '../../core/api';
import { describeError } from '../../core/errors';
import { PHASES, displayLabel, isTerminal, languageLabel, ownerLabel, phaseLabel, statusLabel } from '../../core/models';
import { poll } from '../../core/polling';
import { CodeEditor } from '../../shared/code-editor';
import { type TraceSource, injectRuleHref, injectTraceTrack } from '../../shared/editor-trace';
import { downloadText, formatDate, formatMs } from '../../shared/format';
import { ReportPanel } from '../../shared/report-panel';
import { buildTraceIndex, describeTrace } from '../../shared/trace';

export const DETAIL_REFRESH_MS = 1500;

@Component({
  selector: 'mg-job-detail',
  imports: [RouterLink, MatButtonModule, MatIconModule, MatProgressBarModule, MatTooltipModule, CodeEditor, ReportPanel],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './job-detail.html',
  styleUrl: './job-detail.scss',
})
export class JobDetail {
  readonly id = input<string>();
  readonly scope = input<string>();

  private readonly ruleHref = injectRuleHref();
  private readonly traceTrack = injectTraceTrack();
  private readonly snackBar = inject(MatSnackBar);
  private readonly analytics = inject(Analytics);

  protected readonly resource = inject(Api).job(() => this.id(), () => this.scope());
  protected readonly job = computed(() => (this.resource.hasValue() ? this.resource.value() : null));
  protected readonly error = computed(() => {
    const error = this.resource.error();
    return error ? describeError(error) : null;
  });
  protected readonly running = computed(() => {
    const job = this.job();
    return !!job && !isTerminal(job.status);
  });
  protected readonly phases = computed(() => {
    const phasesMs = this.job()?.metrics?.phasesMs ?? {};
    return PHASES.filter((phase) => phasesMs[phase] !== undefined).map((phase) => ({ phase, ms: phasesMs[phase] }));
  });
  protected readonly trace = computed<TraceSource | null>(() => {
    const report = this.job()?.result?.report;
    return report ? { index: buildTraceIndex(report), ruleHref: this.ruleHref, track: this.traceTrack } : null;
  });
  protected readonly tracedLines = computed(() => this.trace()?.index.size ?? 0);
  protected readonly traceNote = signal('');

  protected readonly sourceEditor = viewChild<CodeEditor>('sourceEditor');
  protected readonly sourceHost = viewChild('sourceEditor', { read: ElementRef<HTMLElement> });
  protected readonly label = languageLabel;
  protected readonly displayLabel = displayLabel;
  protected readonly statusLabel = statusLabel;
  protected readonly ownerLabel = ownerLabel;
  protected readonly phaseLabel = phaseLabel;
  protected readonly formatDate = formatDate;
  protected readonly formatMs = formatMs;

  constructor() {
    poll(this.resource, DETAIL_REFRESH_MS, () => {
      const job = this.job();
      return !!this.error() || !job || isTerminal(job.status);
    });
  }

  protected goToLine(line: number): void {
    const editor = this.sourceHost()?.nativeElement;
    const box = editor?.getBoundingClientRect();
    if (box && (box.top < 0 || box.bottom > window.innerHeight)) editor?.scrollIntoView({ block: 'center', behavior: 'instant' });
    this.sourceEditor()?.highlightLine(line);
    const trace = this.trace()?.index.get(line);
    this.traceNote.set(trace ? describeTrace(trace) : '');
    if (trace) this.traceTrack('abrir');
  }

  protected async copy(): Promise<void> {
    const code = this.job()?.result?.code;
    if (!code) return;
    try {
      await navigator.clipboard.writeText(code);
      this.snackBar.open('Código copiado al portapapeles', 'OK', { duration: 2500 });
      this.analytics.event('copiar-resultado');
    } catch {
      this.snackBar.open('No se pudo copiar: el navegador bloqueó el portapapeles', 'OK', { duration: 4000 });
    }
  }

  protected download(): void {
    const result = this.job()?.result;
    if (!result) return;
    downloadText(result.fileName, result.code);
    this.analytics.event('descargar/archivo');
  }
}
