import { routeKey } from './timing-interceptor';

describe('routeKey', () => {
  it('replaces job ids and drops the query string', () => {
    expect(routeKey('GET', '/api/migrations/20261204-abcdef12')).toBe('GET /api/migrations/:id');
    expect(routeKey('GET', '/api/migrations?limit=100&status=done')).toBe('GET /api/migrations');
    expect(routeKey('GET', '/api/rules')).toBe('GET /api/rules');
    expect(routeKey('GET', '/api/migrations/20261204-1a2b3c4d5e6f7a8b')).toBe('GET /api/migrations/:id');
    expect(routeKey('GET', '/api/projects/P20261204-1a2b3c4d5e6f7a8b/download')).toBe('GET /api/projects/:id/download');
  });

  it('never sends an email in the route', () => {
    expect(routeKey('PUT', '/api/users/0b8f6d2e-4c1a-4e7b-9a3d-000000000001/role')).toBe('PUT /api/users/:id/role');
    expect(routeKey('GET', '/api/users?q=ana%40ejemplo.test')).toBe('GET /api/users');
  });
});
