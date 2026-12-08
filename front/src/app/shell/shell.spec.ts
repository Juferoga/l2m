import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import { signInAs } from '../core/testing';
import { Tour } from '../core/tour';
import { Shell } from './shell';

describe('Shell', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
  });

  async function render() {
    const fixture = TestBed.createComponent(Shell);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush({ status: 'ok', db: 'ok', cache: 'ok', workers: 2 });
    await fixture.whenStable();
    fixture.detectChanges();
    const element: HTMLElement = fixture.nativeElement;
    return { element, nav: [...element.querySelectorAll('nav .nav-label')].map((link) => link.textContent?.trim()) };
  }

  it('renders the brand, the profile from /api/me and the API state', async () => {
    await signInAs('migrador', 'laura.mendez@ejemplo.test');
    const { element, nav } = await render();
    expect(element.querySelector('.brand')?.textContent).toContain('Legacy2Modern');
    expect(nav).toEqual(['Migrar', 'Historial', 'Reglas', 'Métricas']);
    expect(element.querySelector('.avatar')?.textContent?.trim()).toBe('LM');
    expect(element.querySelector('.name')?.textContent?.trim()).toBe('laura.mendez@ejemplo.test');
    expect(element.querySelector('.role')?.textContent?.trim()).toBe('Migrador');
    expect(element.querySelector('.health')?.textContent).toContain('API en línea');
  });

  it('adds Usuarios for admins', async () => {
    await signInAs('admin', 'ana@ejemplo.test', 'Ana Pérez');
    const { element, nav } = await render();
    expect(nav).toEqual(['Migrar', 'Historial', 'Reglas', 'Métricas', 'Usuarios']);
    expect(element.querySelector('a[href="/admin/usuarios"] mat-icon')?.textContent?.trim()).toBe('manage_accounts');
    expect(element.querySelector('.avatar')?.textContent?.trim()).toBe('AP');
    expect(element.querySelector('.role')?.textContent?.trim()).toBe('Administrador');
  });

  it('hides Migrar and Usuarios from auditors', async () => {
    await signInAs('auditor');
    const { element, nav } = await render();
    expect(nav).toEqual(['Historial', 'Reglas', 'Métricas']);
    expect(element.querySelector('.role')?.textContent?.trim()).toBe('Auditor (solo lectura)');
  });

  it('offers the guided tour again from the footer and marks the menu anchors', async () => {
    await signInAs('auditor', 'carolina@ejemplo.test', undefined, { journeys: { tour: { key: 'principal', version: 1, status: 'completed', step: 4 } } });
    const { element } = await render();
    expect([...element.querySelectorAll('[data-tour]')].map((item) => item.getAttribute('data-tour'))).toEqual(['historial', 'reglas', 'metricas', 'ayuda']);
    const help = element.querySelector<HTMLButtonElement>('button.help')!;
    expect(help.getAttribute('aria-label')).toBe('Ver recorrido');
    help.click();
    const tour = TestBed.inject(Tour);
    await vi.waitFor(() => expect(tour.mode()).toBe('replay'));
    tour.skip();
    expect(tour.active()).toBe(false);
  });

  it('names the help button after the screen it explains', async () => {
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({
      providers: [
        provideRouter([
          { path: 'migrar', children: [] },
          { path: 'historial', children: [] },
        ]),
        provideHttpClient(),
        provideHttpClientTesting(),
      ],
    });
    await signInAs('migrador', 'laura.mendez@ejemplo.test', undefined, { journeys: { tour: { key: 'principal', version: 1, status: 'completed', step: 6 } } });
    const router = TestBed.inject(Router);
    await router.navigateByUrl('/migrar');
    const fixture = TestBed.createComponent(Shell);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush({ status: 'ok', db: 'ok', cache: 'ok', workers: 2 });
    const help = () => fixture.nativeElement.querySelector('button.help') as HTMLButtonElement;
    expect(help().getAttribute('aria-label')).toBe('Ver recorrido');
    await router.navigateByUrl('/historial');
    fixture.detectChanges();
    expect(help().getAttribute('aria-label')).toBe('Ayuda de esta pantalla');
    const help$ = vi.spyOn(TestBed.inject(Tour), 'help');
    help().click();
    expect(help$).toHaveBeenCalledOnce();
  });

  it('shows a friendly state when the API is down', async () => {
    const fixture = TestBed.createComponent(Shell);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush(null, { status: 502, statusText: 'Bad Gateway' });
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('.health').textContent).toContain('API no disponible');
  });
});
