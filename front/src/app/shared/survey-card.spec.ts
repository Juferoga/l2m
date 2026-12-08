import { TestBed } from '@angular/core/testing';
import type { SurveyReply, SurveyStage } from '../core/survey';
import { SurveyCard } from './survey-card';

describe('SurveyCard', () => {
  function render(stage: SurveyStage = 'asking', error: string | null = null) {
    const fixture = TestBed.createComponent(SurveyCard);
    fixture.componentRef.setInput('stage', stage);
    fixture.componentRef.setInput('error', error);
    const sent: SurveyReply[] = [];
    let later = 0;
    fixture.componentInstance.send.subscribe((reply) => sent.push(reply));
    fixture.componentInstance.later.subscribe(() => later++);
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    document.body.append(element);
    const radios = () => [...element.querySelectorAll<HTMLButtonElement>('[role="radio"]')];
    const key = (target: Element, name: string) => {
      target.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true }));
      fixture.detectChanges();
    };
    return { fixture, element, sent, later: () => later, radios, key };
  }

  afterEach(() => document.body.querySelectorAll('mg-survey-card').forEach((card) => card.remove()));

  it('is a labelled region, never a modal, with a 1 to 7 radio group and visible ends', () => {
    const { element, radios } = render();
    const region = element.querySelector('[role="region"]')!;
    expect(region.getAttribute('aria-modal')).toBeNull();
    expect(element.querySelector(`#${region.getAttribute('aria-labelledby')}`)?.textContent).toBe('¿Qué tan fácil fue migrar tu código?');
    const group = element.querySelector('[role="radiogroup"]')!;
    expect(group.getAttribute('aria-labelledby')).toBe(region.getAttribute('aria-labelledby'));
    expect(element.querySelector(`#${group.getAttribute('aria-describedby')}`)?.textContent).toContain('Muy difícil');
    expect(radios().map((radio) => radio.textContent?.trim())).toEqual(['1', '2', '3', '4', '5', '6', '7']);
    expect(radios()[0].getAttribute('aria-label')).toBe('1, Muy difícil');
    expect(radios()[6].getAttribute('aria-label')).toBe('7, Muy fácil');
    expect(radios()[3].getAttribute('aria-label')).toBe('4');
    expect(radios().map((radio) => radio.tabIndex)).toEqual([0, -1, -1, -1, -1, -1, -1]);
    expect(element.querySelector('.ends')?.textContent).toContain('Muy fácil');
    expect(element.querySelector('textarea')).toBeNull();
    expect(element.querySelector<HTMLButtonElement>('.send')?.disabled).toBe(true);
    expect(document.activeElement).not.toBe(radios()[0]);
  });

  it('moves and selects with the arrows, Home and End, keeping one tab stop', () => {
    const { radios, key } = render();
    key(radios()[0], 'ArrowRight');
    expect(radios()[0].getAttribute('aria-checked')).toBe('true');
    expect(document.activeElement).toBe(radios()[0]);
    key(radios()[0], 'ArrowRight');
    key(radios()[1], 'ArrowDown');
    expect(radios()[2].getAttribute('aria-checked')).toBe('true');
    expect(document.activeElement).toBe(radios()[2]);
    expect(radios().map((radio) => radio.tabIndex)).toEqual([-1, -1, 0, -1, -1, -1, -1]);
    key(radios()[2], 'ArrowLeft');
    key(radios()[1], 'ArrowUp');
    key(radios()[0], 'ArrowUp');
    expect(radios()[0].getAttribute('aria-checked')).toBe('true');
    key(radios()[0], 'End');
    expect(radios()[6].getAttribute('aria-checked')).toBe('true');
    key(radios()[6], 'ArrowRight');
    expect(radios()[6].getAttribute('aria-checked')).toBe('true');
    key(radios()[6], 'Home');
    expect(document.activeElement).toBe(radios()[0]);
    key(radios()[0], 'a');
    expect(radios()[0].getAttribute('aria-checked')).toBe('true');
  });

  it('shows the optional comment after a score and sends both', () => {
    const { fixture, element, radios, sent } = render();
    radios()[5].click();
    fixture.detectChanges();
    const textarea = element.querySelector('textarea')!;
    expect(textarea.maxLength).toBe(500);
    expect(element.querySelector('.comment')?.textContent).toContain('¿Qué lo hizo fácil o difícil?');
    textarea.value = 'Rápido';
    textarea.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    expect(element.querySelector('.count')?.textContent).toContain('6 / 500');
    element.querySelector<HTMLButtonElement>('.send')!.click();
    expect(sent).toEqual([{ score: 6, comment: 'Rápido' }]);
  });

  it('says "Ahora no" with the button or Esc from inside the card only', () => {
    const { element, later, key } = render();
    element.querySelector<HTMLButtonElement>('.later')!.click();
    expect(later()).toBe(1);
    key(element.querySelector('[role="radio"]')!, 'Escape');
    expect(later()).toBe(2);
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(later()).toBe(2);
  });

  it('locks the controls while sending and shows an error', () => {
    const { fixture, element, radios } = render('sending', 'No se pudo enviar.');
    expect(radios().every((radio) => radio.disabled)).toBe(true);
    expect(element.querySelector('.send')?.textContent).toContain('Enviando…');
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('No se pudo enviar.');
    fixture.componentInstance.score.set(3);
    fixture.detectChanges();
    expect(element.querySelector<HTMLTextAreaElement>('textarea')?.disabled).toBe(true);
  });

  it('announces the thanks politely', () => {
    const { fixture, element } = render();
    const live = element.querySelector('[aria-live="polite"]')!;
    expect(live.textContent?.trim()).toBe('');
    fixture.componentRef.setInput('stage', 'thanks');
    fixture.detectChanges();
    expect(element.querySelector('[aria-live="polite"]')).toBe(live);
    expect(live.textContent).toContain('Gracias');
    expect(element.querySelector('[role="radiogroup"]')).toBeNull();
  });
});
