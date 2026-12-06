import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { StatusDialog } from './status-dialog';

describe('StatusDialog', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideHttpClient(), provideHttpClientTesting()] });
  });

  const rows = (element: HTMLElement) => [...element.querySelectorAll('.check')].map((row) => `${row.querySelector('dt')?.textContent?.trim()}=${row.querySelector('dd')?.textContent?.trim()}`);

  it('lists each service in Spanish', async () => {
    const fixture = TestBed.createComponent(StatusDialog);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush({ status: 'degraded', db: true, cache: false, workers: 2 });
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('h2').textContent).toContain('API degradada');
    expect(rows(fixture.nativeElement)).toEqual(['API=Degradada', 'Base de datos=Conectada', 'Caché=Sin conexión', 'Workers=2 activos']);
  });

  it('hides service details when the API is down', async () => {
    const fixture = TestBed.createComponent(StatusDialog);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush(null, { status: 502, statusText: 'Bad Gateway' });
    await fixture.whenStable();
    expect(rows(fixture.nativeElement)).toEqual(['API=Sin respuesta', 'Base de datos=—', 'Caché=—', 'Workers=—']);
    expect(fixture.nativeElement.querySelector('.when').textContent).toContain('Verificado');
  });
});
