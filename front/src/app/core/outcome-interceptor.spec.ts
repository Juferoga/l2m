import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Analytics } from './analytics';
import { REPLAYED_HEADER, outcomeInterceptor } from './outcome-interceptor';
import { Telemetry } from './telemetry';

describe('outcomeInterceptor', () => {
  let http: HttpClient;
  let backend: HttpTestingController;
  let analytics: { event: ReturnType<typeof vi.fn> };

  beforeEach(() => {
    analytics = { event: vi.fn() };
    TestBed.configureTestingModule({
      providers: [
        provideRouter([]),
        provideHttpClient(withInterceptors([outcomeInterceptor])),
        provideHttpClientTesting(),
        { provide: Analytics, useValue: analytics },
      ],
    });
    http = TestBed.inject(HttpClient);
    backend = TestBed.inject(HttpTestingController);
  });

  afterEach(() => backend.verify());

  it('counts idempotent replays', () => {
    http.post('/api/migrations', {}).subscribe();
    backend.expectOne('/api/migrations').flush({ id: 'x' }, { headers: { [REPLAYED_HEADER]: 'true' } });
    expect(TestBed.inject(Telemetry).pending).toEqual([{ type: 'event', name: 'idempotency_replay', page: 'migrar' }]);
    expect(analytics.event).not.toHaveBeenCalled();
  });

  it('counts in-progress retries and the api error code', () => {
    http.post('/api/projects', {}).subscribe({ error: () => undefined });
    backend.expectOne('/api/projects').flush({ error: 'idempotency_in_progress', message: 'x' }, { status: 409, statusText: 'Conflict' });
    expect(TestBed.inject(Telemetry).pending.map((event) => event.name)).toEqual(['idempotency_retry']);
    expect(analytics.event).toHaveBeenCalledWith('error/idempotency_in_progress');
  });

  it('ignores responses without a code', () => {
    http.get('/api/rules').subscribe({ error: () => undefined });
    backend.expectOne('/api/rules').flush('boom', { status: 500, statusText: 'Server Error' });
    expect(TestBed.inject(Telemetry).pending.length).toBe(0);
    expect(analytics.event).not.toHaveBeenCalled();
  });
});
