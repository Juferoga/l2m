import { HttpErrorResponse } from '@angular/common/http';
import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import { Analytics } from './analytics';
import { Api } from './api';
import { Auth } from './auth';
import { describeError } from './errors';
import { Loading } from './loading';
import type { SurveyAnswer, SurveyOutcome } from './models';
import { Tour } from './tour';

export const CES_KEY = 'ces';
export const CES_VERSION = 1;
export const CES_COMMENT_LIMIT = 500;
export const CES_MIN_RESPONSES = 5;
export const SURVEY_DELAY_MS = 1500;
export const SURVEY_THANKS_MS = 2000;

export type SurveyTarget = { jobId: string } | { projectId: string };
export type SurveyStage = 'asking' | 'sending' | 'thanks';

export interface SurveyReply {
  score: number;
  comment: string;
}

function notDue(error: unknown): boolean {
  return error instanceof HttpErrorResponse && error.status === 409 && (error.error as { error?: unknown } | null)?.error === 'survey_not_due';
}

@Injectable({ providedIn: 'root' })
export class Survey {
  private readonly api = inject(Api);
  private readonly auth = inject(Auth);
  private readonly analytics = inject(Analytics);
  private readonly tour = inject(Tour);
  private readonly loading = inject(Loading);
  private readonly target = signal<SurveyTarget | null>(null);
  private offerTimer?: ReturnType<typeof setTimeout>;
  private closeTimer?: ReturnType<typeof setTimeout>;

  readonly stage = signal<SurveyStage>('asking');
  readonly error = signal<string | null>(null);
  readonly open = computed(() => this.target() !== null);
  readonly visible = computed(() => this.open() && !this.tour.active() && this.loading.cover() === null);
  readonly measurable = computed(() => !this.analytics.optOut() && this.analytics.browser === null);
  readonly due = computed(() => this.auth.canMigrate() && this.auth.profile()?.surveys?.ces?.due === true);

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      clearTimeout(this.offerTimer);
      clearTimeout(this.closeTimer);
    });
  }

  done(target: SurveyTarget): void {
    if (!this.wanted()) return;
    clearTimeout(this.offerTimer);
    this.offerTimer = setTimeout(() => {
      this.offerTimer = undefined;
      if (this.ready()) this.offer(target);
    }, SURVEY_DELAY_MS);
  }

  answer(reply: SurveyReply): void {
    const comment = reply.comment.trim().slice(0, CES_COMMENT_LIMIT);
    this.send('answered', { score: reply.score, ...(comment ? { comment } : {}) });
  }

  dismiss(): void {
    if (this.stage() === 'asking') this.send('dismissed', {});
    else if (this.stage() === 'thanks') this.close();
  }

  private wanted(): boolean {
    return this.due() && this.measurable() && !this.open();
  }

  private ready(): boolean {
    return this.wanted() && !this.tour.active() && this.loading.cover() === null;
  }

  private offer(target: SurveyTarget): void {
    this.auth.markSurveyOffered();
    this.stage.set('asking');
    this.error.set(null);
    this.target.set(target);
  }

  private send(outcome: SurveyOutcome, fields: Partial<SurveyAnswer>): void {
    const target = this.target();
    if (!target || this.stage() === 'sending') return;
    const body: SurveyAnswer = {
      version: CES_VERSION,
      outcome,
      ...fields,
      jobId: 'jobId' in target ? target.jobId : null,
      projectId: 'projectId' in target ? target.projectId : null,
    };
    if (outcome === 'dismissed') this.close();
    else {
      this.stage.set('sending');
      this.error.set(null);
    }
    this.api.surveyResponse(CES_KEY, body).subscribe({
      next: () => this.settle(outcome),
      error: (error: unknown) => {
        if (notDue(error)) this.settle(outcome);
        else if (outcome === 'answered') {
          this.stage.set('asking');
          this.error.set(describeError(error).message);
        }
      },
    });
  }

  private settle(outcome: SurveyOutcome): void {
    this.analytics.event(`encuesta/ces/${outcome}`);
    if (outcome === 'dismissed') return;
    this.stage.set('thanks');
    clearTimeout(this.closeTimer);
    this.closeTimer = setTimeout(() => this.close(), SURVEY_THANKS_MS);
  }

  private close(): void {
    clearTimeout(this.closeTimer);
    this.closeTimer = undefined;
    this.target.set(null);
    this.stage.set('asking');
    this.error.set(null);
  }
}
