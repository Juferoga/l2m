import { TestBed } from '@angular/core/testing';
import { MATERIAL_ANIMATIONS } from '@angular/material/core';
import { MatDialog } from '@angular/material/dialog';
import { openProjectNameDialog } from './project-name-dialog';

describe('ProjectNameDialog', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [{ provide: MATERIAL_ANIMATIONS, useValue: { animationsDisabled: true } }] });
  });

  afterEach(() => TestBed.inject(MatDialog).closeAll());

  function open(name = 'mi cooperativa (v2).zip') {
    let result: string | undefined | null = null;
    openProjectNameDialog(TestBed.inject(MatDialog), { name, size: 2048 }).subscribe((value) => (result = value));
    TestBed.tick();
    const panel = [...document.querySelectorAll<HTMLElement>('mg-project-name-dialog')].at(-1)!;
    const input = panel.querySelector<HTMLInputElement>('input')!;
    const accept = panel.querySelector<HTMLButtonElement>('button.accept')!;
    return { panel, input, accept, result: () => result };
  }

  function type(input: HTMLInputElement, value: string): void {
    input.value = value;
    input.dispatchEvent(new Event('input'));
    TestBed.tick();
  }

  it('prefills the zip name without extension, with the same limits as the strip field', () => {
    const { panel, input } = open();
    expect(panel.querySelector('h2')?.textContent).toContain('Nombra el proyecto');
    expect(panel.querySelector('.file')?.textContent).toContain('mi cooperativa (v2).zip');
    expect(panel.querySelector('.file')?.textContent).toContain('2.0 KiB');
    expect(input.value).toBe('mi-cooperativa-v2');
    expect(input.getAttribute('maxlength')).toBe('60');
    expect(document.querySelector('.mg-dialog')).not.toBeNull();
  });

  it('accepts the typed name trimmed', async () => {
    const { input, accept, result } = open();
    type(input, '  nomina_2026 ');
    accept.click();
    TestBed.tick();
    await vi.waitFor(() => expect(result()).toBe('nomina_2026'));
  });

  it('blocks names the API would reject and explains why', () => {
    const { panel, input, accept } = open();
    type(input, 'con espacio');
    expect(accept.disabled).toBe(true);
    expect(panel.querySelector('.hint')?.textContent).toContain('de 1 a 60 letras');
    expect(input.getAttribute('aria-invalid')).toBe('true');
    type(input, '');
    expect(accept.disabled).toBe(false);
  });

  it('closes without a name on cancel', async () => {
    const { panel, result } = open();
    [...panel.querySelectorAll<HTMLButtonElement>('footer button')].find((button) => button.textContent?.includes('Cancelar'))!.click();
    TestBed.tick();
    await vi.waitFor(() => expect(result()).toBeUndefined());
  });
});
