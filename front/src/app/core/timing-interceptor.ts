import type { HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { finalize } from 'rxjs';
import { Telemetry } from './telemetry';

export function routeKey(method: string, url: string): string {
  const path = url
    .split('?')[0]
    .replace(/\/P?\d{8}-(?:[0-9a-f]{16}|[0-9a-f]{8})(?=\/|$)/, '/:id')
    .replace(/^\/api\/users\/[^/]+/, '/api/users/:email');
  return `${method} ${path}`;
}

export const timingInterceptor: HttpInterceptorFn = (request, next) => {
  const telemetry = inject(Telemetry);
  const started = performance.now();
  return next(request).pipe(finalize(() => telemetry.api(routeKey(request.method, request.url), performance.now() - started)));
};
