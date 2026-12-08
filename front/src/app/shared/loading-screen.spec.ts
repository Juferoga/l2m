import { computed, signal } from '@angular/core';
import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { type HeavyLoad, Loading } from '../core/loading';
import { LoadingScreen } from './loading-screen';

describe('LoadingScreen', () => {
  const cover = signal<HeavyLoad | null>(null);
  const release = vi.fn(() => cover.set(null));
  let fixture: ComponentFixture<LoadingScreen>;
  let element: HTMLElement;
  let compact: boolean;
  let reduced: boolean;

  function render(): void {
    vi.stubGlobal('matchMedia', (query: string) => ({
      matches: (compact && query === '(max-width: 900px)') || (reduced && query === '(prefers-reduced-motion: reduce)'),
      media: query,
    }));
    TestBed.configureTestingModule({ providers: [{ provide: Loading, useValue: { cover, release } }] });
    fixture = TestBed.createComponent(LoadingScreen);
    element = fixture.nativeElement;
    document.body.appendChild(element);
    fixture.detectChanges();
  }

  function open(load: HeavyLoad): HTMLElement {
    cover.set(load);
    fixture.detectChanges();
    return element.querySelector<HTMLElement>('.screen')!;
  }

  function close(): void {
    cover.set(null);
    fixture.detectChanges();
  }

  beforeEach(() => {
    cover.set(null);
    release.mockClear();
    compact = false;
    reduced = false;
  });

  afterEach(() => {
    element.remove();
    document.querySelector('mg-shell')?.remove();
    vi.unstubAllGlobals();
  });

  it('stays empty until a heavy load covers the screen', () => {
    render();
    expect(element.querySelector('.screen')).toBeNull();
    const screen = open({ label: 'Subiendo coop.zip…' });
    expect(screen.getAttribute('role')).toBe('dialog');
    expect(screen.getAttribute('aria-modal')).toBe('true');
    expect(screen.querySelector('mg-shader-backdrop')).not.toBeNull();
    expect(screen.querySelector('mg-brand-mark')).not.toBeNull();
    expect(screen.querySelector('.name')?.textContent).toBe('Legacy2Modern');
    const status = screen.querySelector('[role="status"]')!;
    expect(status.getAttribute('aria-live')).toBe('polite');
    expect(status.textContent).toBe('Subiendo coop.zip…');
  });

  it('follows a live status line', () => {
    render();
    const step = signal('Migrando coop…');
    const label = computed(() => step());
    open({ label });
    step.set('Migrando coop… · Parseo');
    fixture.detectChanges();
    expect(element.querySelector('[role="status"]')?.textContent).toBe('Migrando coop… · Parseo');
  });

  it('offers to keep working in the background, also with Escape', () => {
    render();
    let screen = open({ label: 'Migrando…', detachable: true });
    const away = screen.querySelector<HTMLButtonElement>('.away')!;
    expect(away.textContent?.trim()).toBe('Seguir en segundo plano');
    away.click();
    expect(release).toHaveBeenCalledTimes(1);

    screen = open({ label: 'Migrando…', detachable: true });
    screen.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(release).toHaveBeenCalledTimes(2);
  });

  it('ignores Escape when the load cannot go to the background', () => {
    render();
    const screen = open({ label: 'Remigrando…' });
    expect(screen.querySelector('.away')).toBeNull();
    screen.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(release).not.toHaveBeenCalled();
  });

  it('traps the focus while it covers and gives it back afterwards', async () => {
    render();
    const trigger = document.createElement('button');
    document.body.appendChild(trigger);
    trigger.focus();

    const screen = open({ label: 'Migrando…', detachable: true });
    await fixture.whenStable();
    const away = screen.querySelector<HTMLButtonElement>('.away')!;
    expect(document.activeElement).toBe(away);

    trigger.focus();
    const tab = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true });
    away.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(away);

    close();
    expect(document.activeElement).toBe(trigger);
    trigger.remove();
  });

  it('focuses the screen itself when there is nothing to press', async () => {
    render();
    const screen = open({ label: 'Remigrando…' });
    await fixture.whenStable();
    expect(document.activeElement).toBe(screen);
  });

  it('grows out of the side menu', () => {
    const shell = document.createElement('mg-shell');
    const side = document.createElement('aside');
    side.className = 'side';
    side.getBoundingClientRect = () => ({ top: 0, left: 0, right: 248, bottom: 768 }) as DOMRect;
    shell.appendChild(side);
    document.body.appendChild(shell);
    render();
    const screen = open({ label: 'Migrando…' });
    const { clientWidth, clientHeight } = document.documentElement;
    expect(screen.style.getPropertyValue('--from')).toBe(`inset(0px ${clientWidth - 248}px ${clientHeight - 768}px 0px)`);
  });

  it('grows out of the center without a side menu or on small screens', () => {
    render();
    expect(open({ label: 'Migrando…' }).style.getPropertyValue('--from')).toBe('inset(50% 50% 50% 50%)');
    close();

    compact = true;
    document.body.appendChild(Object.assign(document.createElement('mg-shell'), { innerHTML: '<aside class="side"></aside>' }));
    TestBed.resetTestingModule();
    element.remove();
    render();
    expect(open({ label: 'Migrando…' }).style.getPropertyValue('--from')).toBe('inset(50% 50% 50% 50%)');
  });

  it('keeps the mark still when the user prefers reduced motion', () => {
    reduced = true;
    render();
    const screen = open({ label: 'Migrando…' });
    expect(screen.querySelectorAll('path')).toHaveLength(3);
    expect(screen.querySelector('animate')).toBeNull();
  });
});
