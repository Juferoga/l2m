import { type HttpInterceptorFn, HttpResponse } from '@angular/common/http';
import { inject } from '@angular/core';
import { tap } from 'rxjs';
import { Analytics, apiErrorCode } from './analytics';
import { Telemetry } from './telemetry';

export const REPLAYED_HEADER = 'Idempotent-Replayed';

export const outcomeInterceptor: HttpInterceptorFn = (request, next) => {
  const telemetry = inject(Telemetry);
  const analytics = inject(Analytics);
  return next(request).pipe(
    tap({
      next: (event) => {
        if (event instanceof HttpResponse && event.headers.get(REPLAYED_HEADER) === 'true') telemetry.track('idempotency_replay');
      },
      error: (error: unknown) => {
        const code = apiErrorCode(error);
        if (code === 'idempotency_in_progress') telemetry.track('idempotency_retry');
        if (code) analytics.event(`error/${code}`);
      },
    }),
  );
};
