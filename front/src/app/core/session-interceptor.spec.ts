import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import { firstValueFrom } from 'rxjs';
import { Auth } from './auth';
import { sessionInterceptor } from './session-interceptor';

@Component({ template: '' })
class Blank {}

describe('sessionInterceptor', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [
        provideRouter([
          { path: 'historial', component: Blank },
          { path: 'ingresar', component: Blank },
        ]),
        provideHttpClient(withInterceptors([sessionInterceptor])),
        provideHttpClientTesting(),
      ],
    });
  });

  it('sends the user to the login when the API answers 401', async () => {
    const router = TestBed.inject(Router);
    await router.navigateByUrl('/historial?estado=done');
    const expire = vi.spyOn(TestBed.inject(Auth), 'expire');
    const request = firstValueFrom(TestBed.inject(HttpClient).get('/api/migrations'));
    TestBed.inject(HttpTestingController)
      .expectOne('/api/migrations')
      .flush({ error: 'unauthenticated', message: 'x', details: [] }, { status: 401, statusText: 'Unauthorized' });
    await expect(request).rejects.toMatchObject({ status: 401 });
    await new Promise((resolve) => setTimeout(resolve));
    expect(expire).toHaveBeenCalled();
    expect(router.url).toBe('/ingresar?volver=%2Fhistorial%3Festado%3Ddone');
  });

  it('stays put on 401 when the API runs without login', async () => {
    const router = TestBed.inject(Router);
    await router.navigateByUrl('/historial');
    const auth = TestBed.inject(Auth);
    const loading = auth.load();
    TestBed.inject(HttpTestingController)
      .expectOne('/api/me')
      .flush({ user: 'anonymous', role: 'migrador', authenticated: false, loginRequired: false });
    await loading;
    const expire = vi.spyOn(auth, 'expire');
    const request = firstValueFrom(TestBed.inject(HttpClient).post('/api/journeys/tour/principal/events', {}));
    TestBed.inject(HttpTestingController)
      .expectOne('/api/journeys/tour/principal/events')
      .flush({ error: 'unauthenticated', message: 'x', details: [] }, { status: 401, statusText: 'Unauthorized' });
    await expect(request).rejects.toMatchObject({ status: 401 });
    await new Promise((resolve) => setTimeout(resolve));
    expect(expire).not.toHaveBeenCalled();
    expect(router.url).toBe('/historial');
    expect(auth.name()).toBe('Modo local');
  });

  it('leaves other errors alone', async () => {
    const router = TestBed.inject(Router);
    await router.navigateByUrl('/historial');
    const request = firstValueFrom(TestBed.inject(HttpClient).post('/api/migrations', {}));
    TestBed.inject(HttpTestingController)
      .expectOne('/api/migrations')
      .flush({ error: 'forbidden', message: 'x', details: [] }, { status: 403, statusText: 'Forbidden' });
    await expect(request).rejects.toMatchObject({ status: 403 });
    expect(router.url).toBe('/historial');
  });
});
