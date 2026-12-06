import { DEV_PROFILES, chooseDevProfile, forgetDevProfile, withDevProfile } from './dev-identity';
import { changeRole, listUsers, resetIdentityMock } from './identity-mock';
import type { MockError } from './project-mock';

function rejection(run: () => unknown): MockError {
  try {
    run();
  } catch (error) {
    return error as MockError;
  }
  throw new Error('expected a rejection');
}

describe('identity mock', () => {
  beforeEach(() => {
    resetIdentityMock();
    sessionStorage.clear();
  });

  it('applies the chosen dev profile only to anonymous answers', () => {
    const anonymous = { user: 'anonymous', role: 'migrador' as const, authenticated: false };
    expect(withDevProfile(anonymous)).toEqual(anonymous);
    chooseDevProfile(DEV_PROFILES[2]);
    expect(withDevProfile(anonymous)).toEqual(DEV_PROFILES[2]);
    const real = { user: 'ana@ejemplo.test', role: 'admin' as const, authenticated: true };
    expect(withDevProfile(real)).toBe(real);
    forgetDevProfile();
    expect(withDevProfile(anonymous)).toEqual(anonymous);
  });

  it('searches and pages users with a total', () => {
    const all = listUsers('', 2, 0);
    expect(all.items.length).toBe(2);
    expect(all.total).toBeGreaterThan(2);
    expect(listUsers('carolina', 20, 0).items.map((user) => user.role)).toEqual(['auditor']);
  });

  it('answers the role conflicts of the contract', () => {
    expect(rejection(() => changeRole('plataforma@demo.local', 'migrador')).code).toBe('admin_pinned');
    expect(rejection(() => changeRole(DEV_PROFILES[0].user, 'migrador')).code).toBe('last_admin');
    expect(rejection(() => changeRole('nadie@demo.local', 'admin')).status).toBe(404);
    expect(rejection(() => changeRole(DEV_PROFILES[1].user, 'root')).status).toBe(400);
    expect(changeRole(DEV_PROFILES[1].user, 'admin').role).toBe('admin');
    expect(changeRole(DEV_PROFILES[0].user, 'migrador').role).toBe('migrador');
  });
});
