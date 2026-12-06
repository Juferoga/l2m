import { inject } from '@angular/core';
import { type CanActivateFn, Router } from '@angular/router';
import { Auth, safeReturn } from './auth';

export const authGuard: CanActivateFn = async (_route, state) => {
  const router = inject(Router);
  const signedIn = await inject(Auth).isAuthenticated();
  return signedIn || router.createUrlTree(['/ingresar'], { queryParams: { volver: state.url } });
};

export const guestGuard: CanActivateFn = async (route) => {
  const auth = inject(Auth);
  const router = inject(Router);
  if (!(await auth.isAuthenticated())) return true;
  return router.parseUrl(safeReturn(route.queryParamMap.get('volver') ?? undefined) ?? auth.home());
};

export const migrateGuard: CanActivateFn = async () => {
  const auth = inject(Auth);
  const router = inject(Router);
  await auth.load();
  return auth.canMigrate() || router.createUrlTree(['/historial']);
};

export const adminGuard: CanActivateFn = async () => {
  const auth = inject(Auth);
  const router = inject(Router);
  await auth.load();
  return auth.isAdmin() || router.parseUrl(auth.home());
};
