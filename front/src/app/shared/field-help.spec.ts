import { OverlayContainer } from '@angular/cdk/overlay';
import { TestBed } from '@angular/core/testing';
import { FieldHelp } from './field-help';

describe('FieldHelp', () => {
  async function render() {
    const fixture = TestBed.createComponent(FieldHelp);
    fixture.componentRef.setInput('label', 'Salida de DISPLAY');
    fixture.componentRef.setInput('text', 'Consola para programas interactivos.');
    fixture.componentRef.setInput('helpId', 'display-hint');
    await fixture.whenStable();
    const container = TestBed.inject(OverlayContainer).getContainerElement();
    const trigger = (fixture.nativeElement as HTMLElement).querySelector<HTMLButtonElement>('button')!;
    return { fixture, container, trigger };
  }

  it('keeps the text in the DOM for aria-describedby and names the button', async () => {
    const { fixture, trigger } = await render();
    const hidden = (fixture.nativeElement as HTMLElement).querySelector('#display-hint');
    expect(hidden?.classList).toContain('sr-only');
    expect(hidden?.textContent).toBe('Consola para programas interactivos.');
    expect(trigger.getAttribute('aria-label')).toBe('Ayuda: Salida de DISPLAY');
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
  });

  it('opens on click and closes with Escape or a click outside', async () => {
    const { fixture, container, trigger } = await render();
    trigger.click();
    await fixture.whenStable();
    expect(trigger.getAttribute('aria-expanded')).toBe('true');
    expect(container.querySelector('.panel')?.textContent).toContain('Consola para programas interactivos.');

    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    await fixture.whenStable();
    expect(container.querySelector('.panel')).toBeNull();

    trigger.click();
    await fixture.whenStable();
    container.querySelector<HTMLElement>('.cdk-overlay-backdrop')!.click();
    await fixture.whenStable();
    expect(container.querySelector('.panel')).toBeNull();
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
  });
});
