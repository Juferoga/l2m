import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { type WritableSignal, signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Analytics, type BrowserBlocker } from './analytics';
import { Auth } from './auth';
import { Loading } from './loading';
import type { Role } from './models';
import { CES_COMMENT_LIMIT, SURVEY_DELAY_MS, SURVEY_THANKS_MS, Survey } from './survey';
import { signInAs } from './testing';
import { Tour } from './tour';

const RESPONSES = '/api/surveys/ces/responses';

describe('Survey', () => {
  let http: HttpTestingController;
  let optOut: WritableSignal<boolean>;
  let tourActive: WritableSignal<boolean>;
  let cover: WritableSignal<object | null>;
  let event: ReturnType<typeof vi.fn>;

  async function setup({ role = 'migrador' as Role, due = true, browser = null as BrowserBlocker | null, surveys = true, optedOut = false } = {}) {
    optOut = signal(optedOut);
    tourActive = signal(false);
    cover = signal<object | null>(null);
    event = vi.fn();
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(),
        provideHttpClientTesting(),
        { provide: Analytics, useValue: { optOut, browser, event, once: vi.fn() } },
        { provide: Tour, useValue: { active: tourActive } },
        { provide: Loading, useValue: { cover } },
      ],
    });
    http = TestBed.inject(HttpTestingController);
    await signInAs(role, `${role}@ejemplo.test`, undefined, surveys ? { surveys: { ces: { due } } } : {});
    return TestBed.inject(Survey);
  }

  beforeEach(() => vi.useFakeTimers());

  afterEach(() => {
    vi.useRealTimers();
    http.verify();
  });

  it('offers the card a moment after a done migration and marks it as no longer due', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    expect(survey.open()).toBe(false);
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(true);
    expect(survey.visible()).toBe(true);
    expect(survey.stage()).toBe('asking');
    expect(TestBed.inject(Auth).profile()?.surveys?.ces.due).toBe(false);
    survey.done({ jobId: 'J2' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    http.expectNone(RESPONSES);
  });

  it.each([
    ['opt-out', { optedOut: true }],
    ['Do Not Track', { browser: 'dnt' as const }],
    ['Global Privacy Control', { browser: 'gpc' as const }],
    ['an auditor', { role: 'auditor' as Role }],
    ['due false', { due: false }],
    ['no survey state', { surveys: false }],
  ])('never offers it with %s', async (_name, options) => {
    const survey = await setup(options);
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(false);
  });

  it('skips the offer while the guided tour or the full loading screen is up', async () => {
    const survey = await setup();
    tourActive.set(true);
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(false);
    tourActive.set(false);
    cover.set({ label: 'Migrando…' });
    survey.done({ projectId: 'P1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(false);
    cover.set(null);
    survey.done({ projectId: 'P1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(true);
    tourActive.set(true);
    expect(survey.visible()).toBe(false);
  });

  it('sends an answer with a trimmed comment, thanks and closes after two seconds', async () => {
    const survey = await setup();
    survey.done({ projectId: 'P1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    survey.answer({ score: 6, comment: `  ${'a'.repeat(CES_COMMENT_LIMIT + 10)}  ` });
    expect(survey.stage()).toBe('sending');
    const request = http.expectOne(RESPONSES);
    expect(request.request.method).toBe('POST');
    expect(request.request.body).toEqual({ version: 1, outcome: 'answered', score: 6, comment: 'a'.repeat(CES_COMMENT_LIMIT), jobId: null, projectId: 'P1' });
    survey.answer({ score: 6, comment: '' });
    http.expectNone(RESPONSES);
    request.flush(null, { status: 204, statusText: 'No Content' });
    expect(survey.stage()).toBe('thanks');
    expect(event).toHaveBeenCalledWith('encuesta/ces/answered');
    vi.advanceTimersByTime(SURVEY_THANKS_MS - 1);
    expect(survey.open()).toBe(true);
    vi.advanceTimersByTime(1);
    expect(survey.open()).toBe(false);
  });

  it('leaves out an empty comment', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    survey.answer({ score: 2, comment: '   ' });
    expect(http.expectOne(RESPONSES).request.body).toEqual({ version: 1, outcome: 'answered', score: 2, jobId: 'J1', projectId: null });
  });

  it('closes right away on "Ahora no" and records the dismissal', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    survey.dismiss();
    expect(survey.open()).toBe(false);
    const request = http.expectOne(RESPONSES);
    expect(request.request.body).toEqual({ version: 1, outcome: 'dismissed', jobId: 'J1', projectId: null });
    request.flush(null, { status: 204, statusText: 'No Content' });
    expect(event).toHaveBeenCalledWith('encuesta/ces/dismissed');
    survey.dismiss();
    http.expectNone(RESPONSES);
  });

  it('treats survey_not_due as done without an error', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    survey.answer({ score: 7, comment: '' });
    http.expectOne(RESPONSES).flush({ error: 'survey_not_due', message: 'no', details: [] }, { status: 409, statusText: 'Conflict' });
    expect(survey.stage()).toBe('thanks');
    expect(survey.error()).toBeNull();
    survey.dismiss();
    expect(survey.open()).toBe(false);
  });

  it('keeps the card with a message when the answer fails, and lets a dismissal fail quietly', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    survey.answer({ score: 4, comment: '' });
    http.expectOne(RESPONSES).flush({ error: 'rate_limited', message: 'Demasiadas', details: [] }, { status: 429, statusText: 'Too Many Requests' });
    expect(survey.stage()).toBe('asking');
    expect(survey.error()).toContain('Demasiadas solicitudes');
    expect(event).not.toHaveBeenCalled();
    survey.dismiss();
    http.expectOne(RESPONSES).flush(null, { status: 500, statusText: 'Server Error' });
    expect(survey.open()).toBe(false);
    expect(survey.error()).toBeNull();
    expect(event).not.toHaveBeenCalled();
  });

  it('cancels a pending offer when the service goes away', async () => {
    const survey = await setup();
    survey.done({ jobId: 'J1' });
    TestBed.resetTestingModule();
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    expect(survey.open()).toBe(false);
    http = { verify: () => undefined } as HttpTestingController;
  });
});
