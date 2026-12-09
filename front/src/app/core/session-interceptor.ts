import { HttpErrorResponse, type HttpInterceptorFn } from '@angular/common/http';
import { DOCUMENT } from '@angular/common';
import { inject, isDevMode } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';
import { API } from './api';
import { Auth, signInUrl } from './auth';

export const sessionInterceptor: HttpInterceptorFn = (request, next) => {
  const auth = inject(Auth);
  const router = inject(Router);
  const document = inject(DOCUMENT);
  return next(request).pipe(
    catchError((error: unknown) => {
      if (error instanceof HttpErrorResponse && error.status === 401 && request.url !== API.me && !auth.local()) {
        auth.expire();
        const current = router.url;
        if (!isDevMode()) document.location.assign(signInUrl(current));
        else if (!current.startsWith('/ingresar')) void router.navigate(['/ingresar'], { queryParams: { volver: current } });
      }
      return throwError(() => error);
    }),
  );
};
