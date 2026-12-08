export type SourceLanguage = 'cobol' | 'delphi';
export type TargetLanguage = 'java' | 'node' | 'python' | 'go' | 'rust';
export type JobStatus = 'queued' | 'running' | 'done' | 'failed';
export type Severity = 'info' | 'warning' | 'error' | 'blocking';
export type DisplayMode = 'logger' | 'stdout';
export type Phase = 'lex' | 'parse' | 'transform' | 'generate' | 'report';
export type Scope = 'mine' | 'all';
export type Role = 'admin' | 'migrador' | 'auditor';

export interface MigrationRequest {
  sourceLanguage: SourceLanguage;
  targetLanguage: TargetLanguage;
  code: string;
  fileName?: string;
  display: DisplayMode;
}

export interface JobRequestInfo {
  sourceLanguage: SourceLanguage;
  targetLanguage: TargetLanguage;
  fileName: string | null;
  codeSha256: string;
  lines: number;
  display?: DisplayMode;
}

export interface JobMetrics {
  totalMs: number;
  phasesMs: Partial<Record<Phase, number>>;
  linesIn: number;
  linesOut: number;
  statements: number;
  statementsTranslated: number;
  rulesApplied: number;
  warnings: number;
  blocking?: number;
  coverage: number;
}

export interface AppliedRule {
  id: string;
  title: string;
  count: number;
  lines: number[];
}

export interface ReportWarning {
  line: number;
  code: string;
  severity: Severity;
  message: string;
}

export interface MigrationReport {
  rulesApplied: AppliedRule[];
  warnings: ReportWarning[];
  summary: string;
}

export interface MigrationResult {
  engineVersion: string;
  fileName: string;
  code: string;
  report: MigrationReport;
}

export interface JobEvent {
  jobId: string;
  ts: string;
  phase?: Phase | null;
  level: string;
  message: string;
  durationMs?: number | null;
}

export interface Job {
  id: string;
  createdAt: string;
  updatedAt: string;
  startedAt: string | null;
  finishedAt: string | null;
  status: JobStatus;
  request: JobRequestInfo;
  sourceCode?: string;
  metrics: Partial<JobMetrics>;
  result: MigrationResult | null;
  error: string | null;
  traceId: string | null;
  cacheHit: boolean;
  events?: JobEvent[];
  owner?: string;
  ownerName?: string;
  ownerSelf?: boolean;
}

export interface ProjectFile {
  path: string;
  content?: string;
}

export interface ProjectRequestInfo {
  sourceLanguage: SourceLanguage;
  targetLanguage: TargetLanguage;
  projectName: string;
  files: number;
  lines: number;
  display?: DisplayMode;
}

export interface ProjectMetrics {
  totalMs: number;
  files: number;
  linesIn: number;
  linesOut: number;
  statements: number;
  statementsTranslated: number;
  rulesApplied: number;
  warnings: number;
  blocking?: number;
  coverage: number;
}

export interface ProjectWarning extends ReportWarning {
  path: string;
}

export interface ProjectFileReport {
  path: string;
  output: string[];
  statements: number;
  statementsTranslated: number;
  coverage: number;
  rulesApplied: AppliedRule[];
  warnings: ReportWarning[];
}

export type GraphNodeKind = 'program' | 'copybook' | 'unit';
export type GraphEdgeKind = 'call' | 'copy' | 'uses';

export interface GraphNode {
  id: string;
  path: string;
  kind: GraphNodeKind;
}

export interface GraphEdge {
  from: string;
  to: string;
  kind: GraphEdgeKind;
}

export interface ProjectGraph {
  nodes: GraphNode[];
  edges: GraphEdge[];
}

export interface ProjectReport {
  perFile: ProjectFileReport[];
  rulesApplied: AppliedRule[];
  warnings: ProjectWarning[];
  graph: ProjectGraph;
  ignored: string[];
  summary: string;
}

export interface ProjectResult {
  engineVersion: string;
  files: ProjectFile[];
  entrypoint: string | null;
  report: ProjectReport;
}

export interface ProjectJob {
  id: string;
  createdAt: string;
  updatedAt: string;
  startedAt?: string | null;
  finishedAt?: string | null;
  status: JobStatus;
  request: ProjectRequestInfo;
  metrics: Partial<ProjectMetrics>;
  result?: ProjectResult | null;
  error?: string | null;
  traceId?: string | null;
  cacheHit: boolean;
  events?: JobEvent[];
  owner?: string;
  ownerName?: string;
  ownerSelf?: boolean;
}

export interface ProjectRequest {
  sourceLanguage: SourceLanguage;
  targetLanguage: TargetLanguage;
  projectName?: string;
  file?: File;
  sampleId?: string;
  display: DisplayMode;
}

export interface SampleOrigin {
  repo: string;
  commit: string;
  url: string;
  licencia: string;
  ruta: string;
}

export type SampleLevel = 'basico' | 'medio' | 'dificil';

export const SAMPLE_LEVELS: readonly LanguageOption<SampleLevel>[] = [
  { value: 'basico', label: 'Básico' },
  { value: 'medio', label: 'Medio' },
  { value: 'dificil', label: 'Difícil' },
];

export const SAMPLE_REFERENCE_TARGET: TargetLanguage = 'java';

export interface ProjectSample {
  id: string;
  sourceLanguage: SourceLanguage;
  title: string;
  files: { path: string; content: string }[];
  origen?: SampleOrigin;
  archivos?: number;
  lineas?: number;
  nivel?: SampleLevel;
  cobertura?: Partial<Record<TargetLanguage, number>> | null;
  estado?: string | null;
  motor?: string | null;
  fecha?: string | null;
  github?: string;
  descargable?: boolean;
}

export const SOURCE_EXTENSIONS: Readonly<Record<SourceLanguage, readonly string[]>> = {
  cobol: ['.cbl', '.cob', '.cpy', '.cobol'],
  delphi: ['.pas', '.dpr', '.inc'],
};

export type JourneyStatus = 'started' | 'completed' | 'skipped';
export type JourneyAction = 'started' | 'step' | 'completed' | 'skipped' | 'replayed';
export type ActivationGroup = JourneyStatus | 'none';

export interface JourneyState {
  key: string;
  version: number;
  status: JourneyStatus;
  step: number;
}

export interface JourneyEvent {
  step: number;
  action: JourneyAction;
}

export interface JourneyEvents {
  version: number;
  events: JourneyEvent[];
  measure?: false;
}

export interface UserActivity {
  migrations: number;
  projects: number;
  failed: number;
  lastActivityAt: string | null;
}

export interface UserTour {
  status: JourneyStatus;
  step: number;
  version: number;
}

export interface User {
  id: string;
  email: string;
  role: Role;
  displayName?: string;
  createdAt: string;
  lastSeenAt?: string;
  pinned: boolean;
  self?: boolean;
  activity?: UserActivity;
  tour?: UserTour | null;
}

export interface RevealedEmail {
  id: string;
  email: string;
}

export interface TourSummary {
  key: string;
  version: number;
  users: number;
  started: number;
  completed: number;
  skipped: number;
  steps: { step: number; reached: number }[];
  activation: { group: ActivationGroup; users: number; withSuccess: number }[];
}

export type SurveyOutcome = 'answered' | 'dismissed';

export interface SurveyState {
  due: boolean;
}

export interface SurveyAnswer {
  version: number;
  outcome: SurveyOutcome;
  score?: number;
  comment?: string;
  jobId: string | null;
  projectId: string | null;
}

export interface SurveyPair {
  source: string;
  target: string;
  responses: number;
  score: number;
}

export interface SurveyComment {
  on: string;
  score: number;
  text: string;
}

export interface SurveySummary {
  version: number;
  responses: number;
  dismissed: number;
  score: number | null;
  easy: number | null;
  distribution: number[] | null;
  pairs?: SurveyPair[] | null;
  comments?: SurveyComment[] | null;
}

export interface ErrorResponse {
  error: string;
  message: string;
  details: string[];
}

export interface RuleExample {
  legacy: string;
  java: string;
  node: string;
  python: string;
  go: string;
  rust?: string;
}

export interface RuleInfo {
  id: string;
  sourceLanguage: SourceLanguage;
  title: string;
  description: string;
  example: RuleExample;
  projectOnly?: boolean;
}

export interface WarningInfo {
  code: string;
  sourceLanguage: SourceLanguage;
  severity?: Severity;
  message: string;
}

export interface RuleCatalog {
  engineVersion: string;
  rules: RuleInfo[];
  warnings: WarningInfo[];
}

export interface Sample {
  id: string;
  sourceLanguage: SourceLanguage;
  title: string;
  code: string;
}

export interface DayCount {
  day: string;
  total: number;
  done: number;
  failed: number;
}

export interface MetricsSummary {
  totals: {
    jobs: number;
    done: number;
    failed: number;
    cacheHits: number;
    linesIn: number;
    linesOut: number;
    warnings: number;
    projects?: number;
    projectsDone?: number;
    projectsFailed?: number;
  };
  durationMs: { p50: number; p95: number; max: number };
  bySource: Record<string, number>;
  byTarget: Record<string, number>;
  byRule: Record<string, number>;
  byWarning: Record<string, number>;
  perDay: DayCount[];
  byTargetProjects?: Record<string, number>;
}

export interface Health {
  status: 'ok' | 'degraded';
  db: string | boolean;
  cache: string | boolean;
  workers: number | string;
}

export interface LanguageOption<T extends string> {
  value: T;
  label: string;
}

export const SOURCE_LANGUAGES: readonly LanguageOption<SourceLanguage>[] = [
  { value: 'cobol', label: 'COBOL' },
  { value: 'delphi', label: 'Delphi' },
];

export const TARGET_LANGUAGES: readonly LanguageOption<TargetLanguage>[] = [
  { value: 'java', label: 'Java Spring Boot' },
  { value: 'node', label: 'Node.js' },
  { value: 'python', label: 'Python' },
  { value: 'go', label: 'Go' },
  { value: 'rust', label: 'Rust' },
];

export const DISPLAY_MODES: readonly LanguageOption<DisplayMode>[] = [
  { value: 'logger', label: 'Registro (logger)' },
  { value: 'stdout', label: 'Consola (stdout)' },
];

export const DISPLAY_HELP =
  'Consola (stdout) conviene para programas interactivos (ACCEPT, ReadLn) o para ver la salida tal cual en la terminal. El registro (logger) agrega nivel y hora y en Python y Go escribe a stderr.';

export const JOB_STATUSES: readonly JobStatus[] = ['queued', 'running', 'done', 'failed'];

const STATUS_LABELS: Readonly<Record<string, string>> = {
  queued: 'En cola',
  running: 'En curso',
  done: 'Completada',
  failed: 'Fallida',
  idle: 'Lista',
  submitting: 'Enviando',
  polling: 'En curso',
  error: 'Error',
  blocking: 'Bloqueante',
  warning: 'Advertencia',
  warn: 'Advertencia',
  info: 'Info',
  debug: 'Detalle',
};

export function blockingCount(warnings: readonly Pick<ReportWarning, 'severity'>[] | null | undefined): number {
  return (warnings ?? []).filter((warning) => warning.severity === 'blocking').length;
}

export function blockingSummary(count: number): string {
  return count === 1
    ? 'La migración tiene 1 pendiente bloqueante: el código generado no se comporta igual al original.'
    : `La migración tiene ${count} pendientes bloqueantes: el código generado no se comporta igual al original.`;
}

export function ownerLabel(item: { owner?: string; ownerName?: string; ownerSelf?: boolean }): string {
  if (item.ownerSelf) return 'tú';
  return item.ownerName || item.owner || '—';
}

export function statusLabel(value: string): string {
  return STATUS_LABELS[value] ?? value;
}

export function phaseLabel(value: Phase): string {
  return PHASE_LABELS[value] ?? value;
}

export const PHASES: readonly Phase[] = ['lex', 'parse', 'transform', 'generate', 'report'];

export const PHASE_LABELS: Record<Phase, string> = {
  lex: 'Léxico',
  parse: 'Parseo',
  transform: 'Transformación',
  generate: 'Generación',
  report: 'Reporte',
};

export function isTerminal(status: JobStatus): boolean {
  return status === 'done' || status === 'failed';
}

export function displayLabel(value: DisplayMode | undefined): string {
  return DISPLAY_MODES.find((option) => option.value === (value ?? 'logger'))?.label ?? value ?? '';
}

export function languageLabel(value: string): string {
  return [...SOURCE_LANGUAGES, ...TARGET_LANGUAGES].find((option) => option.value === value)?.label ?? value;
}

export function shortLanguageLabel(value: string): string {
  return languageLabel(value).split(' ')[0];
}
