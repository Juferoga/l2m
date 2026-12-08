import { ChangeDetectionStrategy, Component, ElementRef, computed, input, output, signal, viewChildren } from '@angular/core';
import { MatButtonModule } from '@angular/material/button';
import { CES_COMMENT_LIMIT, type SurveyReply, type SurveyStage } from '../core/survey';

export const CES_QUESTION = '¿Qué tan fácil fue migrar tu código?';
export const CES_SCORES = [1, 2, 3, 4, 5, 6, 7] as const;
export const CES_LOW = 'Muy difícil';
export const CES_HIGH = 'Muy fácil';

const STEPS: Readonly<Record<string, number>> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

let nextId = 0;

@Component({
  selector: 'mg-survey-card',
  imports: [MatButtonModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section class="card" role="region" [attr.aria-labelledby]="titleId" (keydown.escape)="later.emit()">
      @if (stage() === 'thanks') {
        <h2 class="thanks" [id]="titleId">Gracias por contarnos.</h2>
      } @else {
        <span class="eyebrow">Una pregunta</span>
        <h2 [id]="titleId">{{ question }}</h2>
        <div class="scale" role="radiogroup" [attr.aria-labelledby]="titleId" [attr.aria-describedby]="endsId" (keydown)="move($event)">
          @for (value of scores; track value) {
            <button
              #option
              type="button"
              role="radio"
              [attr.aria-checked]="score() === value"
              [attr.aria-label]="labelOf(value)"
              [tabindex]="value === focusable() ? 0 : -1"
              [disabled]="sending()"
              (click)="pick(value)"
            >
              {{ value }}
            </button>
          }
        </div>
        <div class="ends" [id]="endsId">
          <span>1 · {{ low }}</span>
          <span>7 · {{ high }}</span>
        </div>
        @if (score() !== null) {
          <label class="comment">
            <span>¿Qué lo hizo fácil o difícil? <span class="muted">· opcional</span></span>
            <textarea rows="3" [maxLength]="limit" [value]="comment()" [disabled]="sending()" (input)="comment.set($any($event.target).value)"></textarea>
            <span class="count" aria-hidden="true">{{ comment().length }} / {{ limit }}</span>
          </label>
        }
        @if (error(); as message) {
          <p class="error" role="alert">{{ message }}</p>
        }
        <footer class="actions">
          <button matButton type="button" class="later" [disabled]="sending()" (click)="later.emit()">Ahora no</button>
          <button matButton="filled" type="button" class="send" [disabled]="score() === null || sending()" (click)="submit()">{{ sending() ? 'Enviando…' : 'Enviar' }}</button>
        </footer>
      }
      <p class="sr-only" aria-live="polite">{{ stage() === 'thanks' ? 'Gracias por contarnos.' : '' }}</p>
    </section>
  `,
  styleUrl: './survey-card.scss',
})
export class SurveyCard {
  readonly stage = input<SurveyStage>('asking');
  readonly error = input<string | null>(null);

  readonly send = output<SurveyReply>();
  readonly later = output<void>();

  protected readonly question = CES_QUESTION;
  protected readonly scores = CES_SCORES;
  protected readonly low = CES_LOW;
  protected readonly high = CES_HIGH;
  protected readonly limit = CES_COMMENT_LIMIT;
  protected readonly titleId = `mg-survey-title-${nextId}`;
  protected readonly endsId = `mg-survey-ends-${nextId++}`;

  readonly score = signal<number | null>(null);
  readonly comment = signal('');
  protected readonly sending = computed(() => this.stage() === 'sending');
  protected readonly focusable = computed(() => this.score() ?? CES_SCORES[0]);

  private readonly options = viewChildren<ElementRef<HTMLButtonElement>>('option');

  protected labelOf(value: number): string {
    if (value === 1) return `1, ${CES_LOW}`;
    if (value === CES_SCORES.length) return `${value}, ${CES_HIGH}`;
    return String(value);
  }

  protected pick(value: number): void {
    this.score.set(value);
  }

  protected move(event: KeyboardEvent): void {
    const last = CES_SCORES.length;
    const current = this.score() ?? 0;
    const step = STEPS[event.key];
    const next = event.key === 'Home' ? 1 : event.key === 'End' ? last : step ? Math.min(last, Math.max(1, current + step)) : null;
    if (next === null) return;
    event.preventDefault();
    this.score.set(next);
    this.options()[next - 1]?.nativeElement.focus();
  }

  protected submit(): void {
    const score = this.score();
    if (score !== null) this.send.emit({ score, comment: this.comment() });
  }
}
