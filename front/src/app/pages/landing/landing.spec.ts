import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { buildTraceIndex } from '../../shared/trace';
import { Landing } from './landing';
import { DEMO_PINNED_LINE, DEMO_REPORT, DEMO_SOURCE } from './trace-demo';

describe('trace demo', () => {
  const lines = DEMO_SOURCE.split('\n');

  it('points every rule and warning at a matching source line', () => {
    for (const rule of DEMO_REPORT.rulesApplied) {
      expect(rule.count).toBe(rule.lines.length);
      for (const line of rule.lines) expect(lines[line - 1]).toBeDefined();
    }
    const [goto] = DEMO_REPORT.warnings;
    expect(goto.code).toBe('COBOL-GOTO');
    expect(lines[goto.line - 1]).toContain('GO TO');
  });

  it('pins a line that carries a rule', () => {
    expect(buildTraceIndex(DEMO_REPORT).get(DEMO_PINNED_LINE)?.rules.length).toBeGreaterThan(0);
  });
});

describe('Landing', () => {
  let reveal: (visible: boolean) => void;

  beforeEach(() => {
    vi.stubGlobal('matchMedia', (query: string) => ({ matches: query === '(hover: hover)', media: query, addEventListener: () => {}, removeEventListener: () => {} }));
    vi.stubGlobal(
      'IntersectionObserver',
      class {
        constructor(callback: IntersectionObserverCallback) {
          reveal = (visible) => callback([{ isIntersecting: visible } as IntersectionObserverEntry], this as unknown as IntersectionObserver);
        }
        observe() {}
        disconnect() {}
      },
    );
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
  });

  afterEach(() => vi.unstubAllGlobals());

  it('marks the traced lines and pins the demo popover once the section is visible', async () => {
    const fixture = TestBed.createComponent(Landing);
    await fixture.whenStable();
    const section: HTMLElement = fixture.nativeElement.querySelector('#traza');

    expect(section.querySelectorAll('.cm-traced').length).toBe(buildTraceIndex(DEMO_REPORT).size);
    expect(section.querySelectorAll('.cm-content.cm-lineWrapping').length).toBe(2);
    expect(section.querySelector('.cm-trace')).toBeNull();

    reveal(false);
    expect(section.querySelector('.cm-trace')).toBeNull();

    reveal(true);
    const popover = section.querySelector('.cm-trace');
    expect(popover?.textContent).toContain(`Línea ${DEMO_PINNED_LINE}`);
    expect(popover?.querySelector<HTMLAnchorElement>('.cm-trace-link')?.getAttribute('href')).toBe('/reglas?regla=COBOL-MOVE');
  });

  async function render(me: object) {
    const fixture = TestBed.createComponent(Landing);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/api/me').flush(me);
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    return [...element.querySelectorAll<HTMLAnchorElement>('.hero a.solid, .bar a.ghost')].map((link) => [link.textContent?.trim(), link.getAttribute('href')]);
  }

  it('offers Ingresar to visitors', async () => {
    expect(await render({ user: 'anonymous', role: 'migrador', authenticated: false })).toEqual([
      ['Ingresar', '/ingresar'],
      ['Ingresar con Google', '/ingresar'],
    ]);
  });

  it('sends a signed in user back to their panel', async () => {
    expect(await render({ user: 'ana@ejemplo.test', role: 'auditor', authenticated: true })).toEqual([
      ['Ir al panel', '/historial'],
      ['Ir al panel', '/historial'],
    ]);
  });
});
