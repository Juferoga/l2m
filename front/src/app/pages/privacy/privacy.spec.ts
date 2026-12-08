import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Analytics, GOATCOUNTER_SITE, OPT_OUT_KEY } from '../../core/analytics';
import { Privacy } from './privacy';

describe('Privacy', () => {
  function render(site: string | null = 'https://legacy2modern.goatcounter.com/count') {
    TestBed.configureTestingModule({ providers: [provideRouter([]), { provide: GOATCOUNTER_SITE, useValue: site }] });
    const fixture = TestBed.createComponent(Privacy);
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    return { fixture, element, toggle: element.querySelector<HTMLInputElement>('input[role="switch"]')! };
  }

  beforeEach(() => localStorage.removeItem(OPT_OUT_KEY));

  afterEach(() => {
    localStorage.removeItem(OPT_OUT_KEY);
    Object.defineProperty(navigator, 'doNotTrack', { value: undefined, configurable: true });
  });

  it('turns measuring off and back on right away', async () => {
    const { fixture, element, toggle } = render();
    expect(toggle.checked).toBe(false);
    expect(element.querySelector('.state')?.textContent).toContain('Activa');

    toggle.click();
    await fixture.whenStable();
    expect(localStorage.getItem(OPT_OUT_KEY)).toBe('1');
    expect(TestBed.inject(Analytics).active()).toBe(false);
    expect(element.querySelector('.state')?.textContent).toContain('Pediste no medirte');

    toggle.click();
    await fixture.whenStable();
    expect(localStorage.getItem(OPT_OUT_KEY)).toBeNull();
    expect(TestBed.inject(Analytics).active()).toBe(true);
  });

  it('reads a saved opt-out', () => {
    localStorage.setItem(OPT_OUT_KEY, '1');
    const { toggle } = render();
    expect(toggle.checked).toBe(true);
  });

  it('explains when the browser already disables it', () => {
    Object.defineProperty(navigator, 'doNotTrack', { value: '1', configurable: true });
    const { element, toggle } = render();
    expect(element.querySelector('.state')?.textContent).toContain('Do Not Track');
    expect(element.querySelector('.note')).not.toBeNull();
    expect(toggle.disabled).toBe(false);
  });

  it('says it is off in development', () => {
    const { element } = render(null);
    expect(element.querySelector('.state')?.textContent).toContain('desarrollo');
  });

  it('explains the guided tour and what an admin sees, with stable anchors', () => {
    const { element } = render();
    expect([...element.querySelectorAll('h2[id]')].map((heading) => heading.id)).toEqual(['estado', 'goatcounter', 'telemetria', 'accesos', 'recorrido', 'encuesta', 'administracion', 'nunca']);
    expect(element.querySelector('#recorrido')?.closest('section')?.textContent).toContain('sin tu correo');
    expect(element.querySelector('#administracion')?.closest('section')?.textContent).toContain('queda registrado');
    expect(element.querySelector('#encuesta')?.closest('section')?.textContent).toContain('sin el id del trabajo');
    expect(element.querySelector('#encuesta')?.closest('section')?.textContent).toContain('al menos 5 respuestas');
    for (const id of ['recorrido', 'encuesta', 'administracion']) expect(element.querySelector(`#${id}`)?.closest('section')?.textContent).not.toMatch(/anónim/i);
  });
});
