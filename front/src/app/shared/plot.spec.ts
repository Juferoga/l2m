import { CSP_NONCE, Component, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import type { Data } from 'plotly.js-basic-dist-min';
import { PLOTLY_LOADER, Plot, type PlotlyApi, plotlyStyleSheet } from './plot';

@Component({
  imports: [Plot],
  template: `@if (show()) {
    <app-plot label="Gráfica de prueba" [data]="data()" [layout]="{ height: 200 }" />
  }`,
})
class Host {
  readonly show = signal(true);
  readonly data = signal<Data[]>([{ type: 'bar', x: ['a'], y: [1] }]);
}

function setup(loader: () => Promise<PlotlyApi>) {
  TestBed.configureTestingModule({ providers: [{ provide: PLOTLY_LOADER, useValue: loader }] });
  return TestBed.createComponent(Host);
}

describe('Plot', () => {
  let fake: { react: ReturnType<typeof vi.fn>; purge: ReturnType<typeof vi.fn>; Plots: { resize: ReturnType<typeof vi.fn> } };

  beforeEach(() => {
    fake = { react: vi.fn(), purge: vi.fn(), Plots: { resize: vi.fn() } };
  });

  it('draws once the library loads and redraws when data changes', async () => {
    const fixture = setup(() => Promise.resolve(fake as unknown as PlotlyApi));
    await fixture.whenStable();
    expect(fake.react).toHaveBeenCalledTimes(1);
    const [element, data, layout, config] = fake.react.mock.calls[0];
    expect(element).toBeInstanceOf(HTMLDivElement);
    expect((element as HTMLElement).getAttribute('aria-label')).toBe('Gráfica de prueba');
    expect(data).toEqual([{ type: 'bar', x: ['a'], y: [1] }]);
    expect(layout).toMatchObject({ autosize: true, height: 200 });
    expect(config).toMatchObject({ displaylogo: false });

    fixture.componentInstance.data.set([{ type: 'bar', x: ['b'], y: [2] }]);
    await fixture.whenStable();
    expect(fake.react).toHaveBeenCalledTimes(2);
    expect(fake.react.mock.calls[1][1]).toEqual([{ type: 'bar', x: ['b'], y: [2] }]);
  });

  it('purges the chart on destroy', async () => {
    const fixture = setup(() => Promise.resolve(fake as unknown as PlotlyApi));
    await fixture.whenStable();
    fixture.componentInstance.show.set(false);
    await fixture.whenStable();
    expect(fake.purge).toHaveBeenCalledTimes(1);
  });

  it('resizes when the container changes size', async () => {
    let notify: () => void = () => undefined;
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(callback: () => void) {
          notify = callback;
        }
        observe() {}
        disconnect() {}
      },
    );
    const fixture = setup(() => Promise.resolve(fake as unknown as PlotlyApi));
    await fixture.whenStable();
    notify();
    expect(fake.Plots.resize).toHaveBeenCalledTimes(1);
    vi.unstubAllGlobals();
  });

  it('shows a fallback when the library fails to load', async () => {
    const fixture = setup(() => Promise.reject(new Error('offline')));
    await fixture.whenStable();
    await fixture.whenStable();
    expect(fixture.nativeElement.textContent).toContain('No se pudo cargar la gráfica');
    expect(fake.react).not.toHaveBeenCalled();
  });
});

describe('plotlyStyleSheet', () => {
  afterEach(() => document.getElementById('plotly.js-style-global')?.remove());

  it('creates the Plotly stylesheet once with the CSP nonce', () => {
    plotlyStyleSheet(document, 'abc123');
    plotlyStyleSheet(document, 'otro');
    const styles = document.querySelectorAll('#plotly\\.js-style-global');
    expect(styles.length).toBe(1);
    expect(styles[0].getAttribute('nonce')).toBe('abc123');
  });

  it('prepares the stylesheet before the default loader imports Plotly', async () => {
    TestBed.configureTestingModule({ providers: [{ provide: CSP_NONCE, useValue: 'abc123' }] });
    const loading = TestBed.inject(PLOTLY_LOADER)().catch(() => null);
    expect(document.getElementById('plotly.js-style-global')?.getAttribute('nonce')).toBe('abc123');
    await loading;
  });

  it('leaves Plotly alone without a nonce', () => {
    plotlyStyleSheet(document, null);
    expect(document.getElementById('plotly.js-style-global')).toBeNull();
  });
});
