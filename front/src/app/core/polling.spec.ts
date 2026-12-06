import { Observable, Subject, of, throwError } from 'rxjs';
import { PollTimeoutError } from './errors';
import type { Job } from './models';
import { POLL_BACKOFF, backoffDelay, pollJob } from './polling';
import { makeJob, makeProject } from './testing';

describe('pollJob', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('grows the delay up to the maximum', () => {
    expect(backoffDelay(0)).toBe(POLL_BACKOFF.initialMs);
    expect(backoffDelay(1)).toBe(400);
    expect(backoffDelay(50)).toBe(POLL_BACKOFF.maxMs);
  });

  it('polls with backoff until the job is terminal', () => {
    const responses = [makeJob({}, 'queued'), makeJob({}, 'running'), makeJob({}, 'done')];
    const load = vi.fn(() => of(responses.shift() as Job));
    const seen: string[] = [];
    let completed = false;
    pollJob(load).subscribe({ next: (job) => seen.push(job.status), complete: () => (completed = true) });

    vi.advanceTimersByTime(backoffDelay(0) - 1);
    expect(load).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(seen).toEqual(['queued']);
    vi.advanceTimersByTime(backoffDelay(1));
    expect(seen).toEqual(['queued', 'running']);
    vi.advanceTimersByTime(backoffDelay(2));
    expect(seen).toEqual(['queued', 'running', 'done']);
    expect(completed).toBe(true);
    vi.advanceTimersByTime(60_000);
    expect(load).toHaveBeenCalledTimes(3);
  });

  it('stops polling when unsubscribed', () => {
    const load = vi.fn(() => of(makeJob({}, 'running')));
    const subscription = pollJob(load).subscribe();
    vi.advanceTimersByTime(backoffDelay(0));
    expect(load).toHaveBeenCalledTimes(1);
    subscription.unsubscribe();
    vi.advanceTimersByTime(60_000);
    expect(load).toHaveBeenCalledTimes(1);
  });

  it('retries transient errors and then gives up', () => {
    const options = { ...POLL_BACKOFF, maxErrors: 2 };
    const load = vi.fn((): Observable<Job> => throwError(() => new Error('boom')));
    let failure: unknown;
    pollJob(load, options).subscribe({ error: (error) => (failure = error) });
    vi.advanceTimersByTime(60_000);
    expect(load).toHaveBeenCalledTimes(3);
    expect((failure as Error).message).toBe('boom');
  });

  it('fails with a timeout after the maximum attempts', () => {
    const options = { ...POLL_BACKOFF, maxAttempts: 3 };
    const load = vi.fn(() => of(makeJob({}, 'running')));
    let failure: unknown;
    pollJob(load, options).subscribe({ error: (error) => (failure = error) });
    vi.advanceTimersByTime(60_000);
    expect(load).toHaveBeenCalledTimes(3);
    expect(failure).toBeInstanceOf(PollTimeoutError);
  });

  it('waits for a slow response before scheduling the next poll', () => {
    const pending = new Subject<Job>();
    const load = vi.fn(() => pending.asObservable());
    pollJob(load).subscribe();
    vi.advanceTimersByTime(10_000);
    expect(load).toHaveBeenCalledTimes(1);
  });

  it('polls any resource with a status, such as a project', () => {
    const responses = [makeProject({}, 'running'), makeProject({}, 'done')];
    const load = vi.fn(() => of(responses.shift()!));
    const seen: string[] = [];
    pollJob(load).subscribe((project) => seen.push(`${project.status}:${project.result ? project.result.files.length : 0}`));
    vi.advanceTimersByTime(backoffDelay(0) + backoffDelay(1));
    expect(seen).toEqual(['running:0', 'done:4']);
  });
});
