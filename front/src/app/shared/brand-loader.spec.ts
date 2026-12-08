import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Loading } from '../core/loading';
import { BrandLoader } from './brand-loader';

describe('BrandLoader', () => {
  const visible = signal(false);

  function render(reduced: boolean): HTMLElement {
    vi.stubGlobal('matchMedia', (query: string) => ({ matches: reduced && query === '(prefers-reduced-motion: reduce)', media: query }));
    TestBed.configureTestingModule({ providers: [{ provide: Loading, useValue: { visible } }] });
    const fixture = TestBed.createComponent(BrandLoader);
    fixture.detectChanges();
    return fixture.nativeElement;
  }

  beforeEach(() => visible.set(false));
  afterEach(() => vi.unstubAllGlobals());

  it('keeps a polite status region and only fills it while loading', () => {
    const element = render(false);
    expect(element.getAttribute('role')).toBe('status');
    expect(element.getAttribute('aria-live')).toBe('polite');
    expect(element.textContent?.trim()).toBe('');

    visible.set(true);
    TestBed.tick();
    expect(element.textContent?.trim()).toBe('Cargando…');
    expect(element.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('draws the brand mark and morphs it with the favicon cycle', () => {
    visible.set(true);
    const element = render(false);
    const paths = [...element.querySelectorAll('path')];
    expect(paths.map((path) => path.getAttribute('d'))).toEqual(['M12 18H24L33 22H52', 'M12 10H24L33 32H52', 'M12 34H24L33 42H52']);
    const morph = paths[0].querySelector('animate')!;
    expect(morph.getAttribute('values')).toBe('M12 18H24L33 22H52;M12 22H24L33 22H52;M12 18H24L33 22H52');
    expect(morph.getAttribute('dur')).toBe('6000ms');
    expect(element.querySelector<HTMLElement>('mg-brand-mark')!.style.getPropertyValue('--spin')).toBe('1000ms');
  });

  it('keeps the mark still when the user prefers reduced motion', () => {
    visible.set(true);
    const element = render(true);
    expect(element.querySelectorAll('path')).toHaveLength(3);
    expect(element.querySelector('animate')).toBeNull();
  });
});
