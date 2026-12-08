import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output, signal } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { MatButtonToggleModule } from '@angular/material/button-toggle';
import { MatIconModule } from '@angular/material/icon';
import {
  type ProjectSample,
  SAMPLE_LEVELS,
  SAMPLE_REFERENCE_TARGET,
  SOURCE_LANGUAGES,
  type SampleLevel,
  type SourceLanguage,
  type TargetLanguage,
  languageLabel,
  shortLanguageLabel,
} from '../core/models';
import { formatCount } from './format';

export const THIRD_PARTY_NOTE = 'Código de terceros bajo su licencia original; se descarga al construir la imagen, nunca en tiempo de ejecución.';
export const ZIP_LIMITS_NOTE = 'Para probarlos con tu propio .zip, abre la carpeta en GitHub (fijada al commit), descárgala y comprímela: hasta 200 archivos, 64 KiB y 5000 líneas por archivo.';

function counted(value: number, one: string, many: string): string {
  return `${formatCount(value)} ${value === 1 ? one : many}`;
}

export function sampleCoverage(sample: ProjectSample, target: TargetLanguage): { ratio: number; target: TargetLanguage } | null {
  const coverage = sample.cobertura;
  if (!coverage) return null;
  const chosen = coverage[target] !== undefined ? target : SAMPLE_REFERENCE_TARGET;
  const ratio = coverage[chosen];
  return ratio === undefined ? null : { ratio, target: chosen };
}

export function coverageLabel(sample: ProjectSample, target: TargetLanguage): string | null {
  const coverage = sampleCoverage(sample, target);
  return coverage ? `≈ ${Math.round(coverage.ratio * 100)} % traducido en ${shortLanguageLabel(coverage.target)}` : null;
}

export function sampleSize(sample: ProjectSample): string {
  const files = counted(sample.archivos ?? sample.files.length, 'archivo', 'archivos');
  return sample.lineas === undefined ? files : `${files} · ${counted(sample.lineas, 'línea', 'líneas')}`;
}

export function githubUrl(sample: ProjectSample): string | null {
  return sample.origen?.url ?? sample.github ?? null;
}

export function fromRepo(sample: ProjectSample): boolean {
  return githubUrl(sample) !== null;
}

@Component({
  selector: 'mg-sample-catalog',
  imports: [MatButtonModule, MatButtonToggleModule, MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './sample-catalog.html',
  styleUrl: './sample-catalog.scss',
})
export class SampleCatalog {
  readonly samples = input.required<readonly ProjectSample[]>();
  readonly initialLanguage = input<SourceLanguage | null>(null, { alias: 'language' });
  readonly target = input<TargetLanguage>(SAMPLE_REFERENCE_TARGET);
  readonly downloading = input<string | null>(null);
  readonly pick = output<ProjectSample>();
  readonly download = output<ProjectSample>();
  readonly github = output<ProjectSample>();

  protected readonly sources = SOURCE_LANGUAGES;
  protected readonly levels = SAMPLE_LEVELS;
  protected readonly label = languageLabel;
  protected readonly size = sampleSize;
  protected readonly url = githubUrl;
  protected readonly repo = fromRepo;
  protected readonly zipNote = ZIP_LIMITS_NOTE;
  protected readonly thirdPartyNote = THIRD_PARTY_NOTE;
  protected readonly shortCommit = (commit: string) => commit.slice(0, 7);

  readonly language = linkedSignal<SourceLanguage | null>(() => this.initialLanguage());
  readonly level = signal<SampleLevel | null>(null);

  readonly visible = computed(() => {
    const language = this.language();
    const level = this.level();
    return this.samples().filter((sample) => (!language || sample.sourceLanguage === language) && (!level || sample.nivel === level));
  });
  readonly anyRepo = computed(() => this.visible().some(fromRepo));
  readonly countLine = computed(() => `${this.visible().length} de ${counted(this.samples().length, 'ejemplo', 'ejemplos')}`);

  protected levelLabel(level: SampleLevel): string {
    return SAMPLE_LEVELS.find((option) => option.value === level)?.label ?? level;
  }

  protected levelRank(level: SampleLevel): number {
    return SAMPLE_LEVELS.findIndex((option) => option.value === level) + 1;
  }

  protected coverage(sample: ProjectSample): string | null {
    return coverageLabel(sample, this.target());
  }
}
