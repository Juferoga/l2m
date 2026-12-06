import type { HttpInterceptorFn } from '@angular/common/http';
import type { DevIdentity } from './auth';

export const devInterceptors: HttpInterceptorFn[] = [];

export const devIdentity: DevIdentity = {
  login: null,
  forget: () => undefined,
};
