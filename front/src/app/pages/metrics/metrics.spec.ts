import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import type { MetricsSummary, Role } from '../../core/models';
import { signInAs } from '../../core/testing';
import { PLOTLY_LOADER, type PlotlyApi } from '../../shared/plot';
import { Metrics } from './metrics';
import { type ChartPalette, categoryChart, durationChart, perDayChart, rankingChart, topEntries } from './metrics-charts';

const summary: MetricsSummary = {
  totals: { jobs: 10, done: 8, failed: 2, cacheHits: 5, linesIn: 100, linesOut: 90, warnings: 4 },
  durationMs: { p50: 3, p95: 12, max: 40 },
  bySource: { cobol: 7, delphi: 3 },
  byTarget: { java: 4, go: 6 },
  byRule: { 'COBOL-IF': 9, 'COBOL-MOVE': 2 },
  byWarning: {},
  perDay: [
    { day: '2026-12-03', total: 4, done: 3, failed: 1 },
    { day: '2026-12-04', total: 6, done: 5, failed: 1 },
  ],
};

const palette: ChartPalette = {
  primary: 'p',
  secondary: 's',
  tertiary: 't',
  success: 'ok',
  error: 'e',
  onSurface: 'on',
  onSurfaceVariant: 'onv',
  outlineVariant: 'ov',
};

describe('metrics charts', () => {
  it('orders the top entries and drops zeros', () => {
    expect(topEntries({ a: 2, b: 4, c: 0 })).toEqual([
      ['b', 4],
      ['a', 2],
    ]);
    expect(topEntries(undefined)).toEqual([]);
  });

  it('builds three daily lines with theme colors', () => {
    const chart = perDayChart(summary.perDay, palette);
    expect(chart.data.map((trace) => (trace as { name: string }).name)).toEqual(['Total', 'Completadas', 'Fallidas']);
    expect((chart.data[2] as { line: { color: string } }).line.color).toBe('e');
    expect((chart.data[0] as { y: number[] }).y).toEqual([4, 6]);
    expect(chart.layout.font?.color).toBe('on');
  });

  it('builds category, ranking and duration bars', () => {
    const target = categoryChart(summary.byTarget, 't', palette, (key) => key.toUpperCase());
    expect((target.data[0] as { x: string[] }).x).toEqual(['GO', 'JAVA']);
    const ranking = rankingChart(summary.byRule, 'p', palette);
    expect((ranking.data[0] as { y: string[]; orientation: string }).y).toEqual(['COBOL-MOVE', 'COBOL-IF']);
    const duration = durationChart(summary.durationMs, palette);
    expect((duration.data[0] as { x: number[] }).x).toEqual([3, 12, 40]);
  });
});

describe('Metrics', () => {
  it('renders totals and one plot per chart', async () => {
    const fake: PlotlyApi = { react: vi.fn(), purge: vi.fn(), Plots: { resize: vi.fn() } };
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), { provide: PLOTLY_LOADER, useValue: () => Promise.resolve(fake) }],
    });
    const fixture = TestBed.createComponent(Metrics);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/api/metrics/summary').flush(summary);
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    expect(element.querySelectorAll('.tile').length).toBe(6);
    expect(element.querySelectorAll('app-plot').length).toBe(6);
    await fixture.whenStable();
    expect(fake.react).toHaveBeenCalledTimes(6);
  });

  describe('without data', () => {
    const empty: MetricsSummary = {
      totals: { jobs: 0, done: 0, failed: 0, cacheHits: 0, linesIn: 0, linesOut: 0, warnings: 0, projects: 0, projectsDone: 0, projectsFailed: 0 },
      durationMs: { p50: 0, p95: 0, max: 0 },
      bySource: {},
      byTarget: {},
      byRule: {},
      byWarning: {},
      perDay: [],
    };

    async function render(role: Role, data: MetricsSummary) {
      const fake: PlotlyApi = { react: vi.fn(), purge: vi.fn(), Plots: { resize: vi.fn() } };
      TestBed.configureTestingModule({
        providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting(), { provide: PLOTLY_LOADER, useValue: () => Promise.resolve(fake) }],
      });
      await signInAs(role);
      const fixture = TestBed.createComponent(Metrics);
      fixture.detectChanges();
      TestBed.inject(HttpTestingController).expectOne('/api/metrics/summary').flush(data);
      await fixture.whenStable();
      fixture.detectChanges();
      return fixture.nativeElement as HTMLElement;
    }

    it('shows an empty state instead of charts in zero', async () => {
      const element = await render('migrador', empty);
      const state = element.querySelector('.empty');
      expect(state?.getAttribute('role')).toBe('status');
      expect(state?.querySelector('h2')?.textContent).toContain('Todavía no hay migraciones registradas');
      expect(state?.querySelector('a')?.getAttribute('href')).toBe('/migrar');
      expect(element.querySelector('.tile')).toBeNull();
      expect(element.querySelector('app-plot')).toBeNull();
    });

    it('keeps the auditor text neutral', async () => {
      const element = await render('auditor', empty);
      expect(element.querySelector('.empty h2')).not.toBeNull();
      expect(element.querySelector('.empty a')).toBeNull();
    });

    it('keeps the charts when only projects were migrated', async () => {
      const element = await render('auditor', { ...empty, totals: { ...empty.totals, projects: 1, projectsDone: 1 } });
      expect(element.querySelector('.empty')).toBeNull();
      expect(element.querySelectorAll('app-plot').length).toBe(6);
    });
  });
});
