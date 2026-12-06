import type { Me } from '../app/core/auth';

const STORAGE_KEY = 'mg.dev.identity';

export const DEV_PROFILES: readonly Me[] = [
  { user: 'laura.mendez@demo.local', displayName: 'Laura Méndez', role: 'admin', authenticated: true },
  { user: 'andres.rojas@demo.local', displayName: 'Andrés Rojas', role: 'migrador', authenticated: true },
  { user: 'carolina.pardo@demo.local', displayName: 'Carolina Pardo', role: 'auditor', authenticated: true },
];

export function chosenProfile(): Me | null {
  try {
    const stored = JSON.parse(sessionStorage.getItem(STORAGE_KEY) ?? 'null') as Me | null;
    return stored && typeof stored.user === 'string' ? stored : null;
  } catch {
    return null;
  }
}

export function withDevProfile(me: Me): Me {
  return me.authenticated ? me : (chosenProfile() ?? me);
}

export function chooseDevProfile(profile: Me): void {
  sessionStorage.setItem(STORAGE_KEY, JSON.stringify(profile));
}

export function forgetDevProfile(): void {
  sessionStorage.removeItem(STORAGE_KEY);
}
