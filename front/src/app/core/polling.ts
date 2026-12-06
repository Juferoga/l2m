import { DestroyRef, inject } from '@angular/core';
import { EMPTY, Observable, defer, expand, retry, switchMap, throwError, timer } from 'rxjs';
import { PollTimeoutError } from './errors';
import { type JobStatus, isTerminal } from './models';

export interface BackoffOptions {
  initialMs: number;
  factor: number;
  maxMs: number;
  maxAttempts: number;
  maxErrors: number;
}

export const POLL_BACKOFF: BackoffOptions = { initialMs: 250, factor: 1.6, maxMs: 3000, maxAttempts: 60, maxErrors: 3 };

export function backoffDelay(attempt: number, options: BackoffOptions = POLL_BACKOFF): number {
  return Math.min(options.maxMs, Math.round(options.initialMs * options.factor ** attempt));
}

export function pollJob<T extends { status: JobStatus }>(load: () => Observable<T>, options: BackoffOptions = POLL_BACKOFF): Observable<T> {
  return defer(() => {
    let attempt = 0;
    const next = (): Observable<T> => {
      if (attempt >= options.maxAttempts) return throwError(() => new PollTimeoutError());
      const delay = backoffDelay(attempt++, options);
      return timer(delay).pipe(
        switchMap(() => load()),
        retry({ count: options.maxErrors, delay: (_error, count) => timer(backoffDelay(count, options)) }),
      );
    };
    return next().pipe(expand((job) => (isTerminal(job.status) ? EMPTY : next())));
  });
}

export interface Reloadable {
  reload(): boolean;
}

export function poll(resource: Reloadable, intervalMs: number, pausedWhen: () => boolean = () => false): void {
  const handle = setInterval(() => {
    if (!pausedWhen()) resource.reload();
  }, intervalMs);
  inject(DestroyRef).onDestroy(() => clearInterval(handle));
}
