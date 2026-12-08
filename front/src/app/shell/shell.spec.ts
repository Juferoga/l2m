import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { MatDialog } from '@angular/material/dialog';
import { Router, provideRouter } from '@angular/router';
import { Auth } from '../core/auth';
import { SURVEY_DELAY_MS, Survey } from '../core/survey';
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
    return { fixture, element, nav: [...element.querySelectorAll('nav .nav-label')].map((link) => link.textContent?.trim()) };
  }

  it('renders the brand, the profile from /api/me and the API state', async () => {
    await signInAs('migrador', 'laura.mendez@ejemplo.test');
    const { element, nav } = await render();
    expect(element.querySelector('.brand')?.textContent).toContain('Legacy2Modern');
    expect(nav).toEqual(['Migrar', 'Historial', 'Reglas', 'Métricas']);
    expect(element.querySelector('.avatar')?.textContent?.trim()).toBe('LM');
    expect(element.querySelector('.name')?.textContent?.trim()).toBe('laura.mendez@ejemplo.test');
    expect(element.querySelector('.role')?.textContent?.trim()).toBe('Migrador');
    expect(element.querySelector('[role="status"]')?.textContent).toContain('API en línea');
    expect(element.querySelector('.health')?.getAttribute('aria-label')).toBe('API en línea, ver detalle');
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

  it('keeps a single named navigation that marks the current page', async () => {
    TestBed.resetTestingModule();
    TestBed.configureTestingModule({
      providers: [provideRouter(['migrar', 'historial', 'reglas', 'metricas', 'admin/usuarios'].map((path) => ({ path, children: [] }))), provideHttpClient(), provideHttpClientTesting()],
    });
    await signInAs('admin', 'ana@ejemplo.test', 'Ana Pérez');
    await TestBed.inject(Router).navigateByUrl('/historial');
    const { element } = await render();
    const navs = element.querySelectorAll('nav');
    expect(navs).toHaveLength(1);
    expect(navs[0].getAttribute('aria-label')).toBe('Principal');
    expect(element.querySelectorAll('a.link')).toHaveLength(5);
    expect([...element.querySelectorAll('[aria-current="page"]')].map((link) => link.textContent?.trim())).toEqual(['historyHistorial']);
  });

  it('opens the account menu from the keyboard, closes it with Escape and signs out from it', async () => {
    await signInAs('migrador', 'laura.mendez@ejemplo.test', 'Laura Méndez');
    const { fixture, element } = await render();
    const trigger = element.querySelector<HTMLButtonElement>('button.account')!;
    trigger.style.display = 'flex';
    const expanded = () => {
      fixture.detectChanges();
      return trigger.getAttribute('aria-expanded');
    };
    expect(trigger.getAttribute('aria-label')).toBe('Cuenta de Laura Méndez, API en línea');
    expect(trigger.getAttribute('aria-haspopup')).toBe('menu');
    const open = async () => {
      trigger.focus();
      trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', keyCode: 13, bubbles: true }));
      trigger.click();
      await vi.waitFor(() => expect(document.querySelector('.mat-mdc-menu-panel')).not.toBeNull());
      return document.querySelector<HTMLElement>('.mat-mdc-menu-panel')!;
    };
    const panel = await open();
    expect(expanded()).toBe('true');
    expect(panel.querySelector('.account-name')?.textContent?.trim()).toBe('Laura Méndez');
    expect(panel.querySelector('.account-role')?.textContent?.trim()).toBe('Migrador');
    expect([...panel.querySelectorAll('[role="menuitem"] .mat-mdc-menu-item-text')].map((item) => item.textContent?.trim())).toEqual(['API en línea', 'Cerrar sesión']);
    await vi.waitFor(() => expect(document.activeElement?.getAttribute('role')).toBe('menuitem'));
    panel.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', keyCode: 27, bubbles: true }));
    await vi.waitFor(() => expect(document.querySelector('.mat-mdc-menu-panel')).toBeNull());
    expect(expanded()).toBe('false');
    await vi.waitFor(() => expect(document.activeElement).toBe(trigger));
    const signOut = vi.spyOn(TestBed.inject(Auth), 'signOut').mockReturnValue(undefined);
    (await open()).querySelector<HTMLButtonElement>('.account-out')!.click();
    expect(signOut).toHaveBeenCalledOnce();
  });

  it('opens the system status from the account menu', async () => {
    await signInAs('auditor');
    const { element } = await render();
    const dialog = vi.spyOn(TestBed.inject(MatDialog), 'open').mockReturnValue({} as never);
    element.querySelector<HTMLButtonElement>('button.account')!.click();
    await vi.waitFor(() => expect(document.querySelector('.account-status')).not.toBeNull());
    const status = document.querySelector<HTMLButtonElement>('.account-status')!;
    expect(status.getAttribute('aria-label')).toBe('API en línea, ver detalle');
    status.click();
    expect(dialog).toHaveBeenCalledOnce();
    expect(dialog.mock.lastCall![1]?.restoreFocus).toBe(element.querySelector('button.account'));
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

  it('floats the survey card over the content after a done migration and answers through the service', async () => {
    await signInAs('migrador', 'laura.mendez@ejemplo.test', undefined, { journeys: { tour: { key: 'principal', version: 1, status: 'completed', step: 6 } }, surveys: { ces: { due: true } } });
    const { element } = await render();
    const survey = TestBed.inject(Survey);
    vi.useFakeTimers();
    survey.done({ jobId: 'J1' });
    vi.advanceTimersByTime(SURVEY_DELAY_MS);
    vi.useRealTimers();
    TestBed.tick();
    const card = element.querySelector('mg-survey-card.survey');
    expect(card?.querySelector('[role="region"]')).not.toBeNull();
    const dismiss = vi.spyOn(survey, 'dismiss').mockReturnValue(undefined);
    card!.querySelector<HTMLButtonElement>('.later')!.click();
    expect(dismiss).toHaveBeenCalledOnce();
    const answer = vi.spyOn(survey, 'answer').mockReturnValue(undefined);
    card!.querySelector<HTMLButtonElement>('[role="radio"]')!.click();
    TestBed.tick();
    card!.querySelector<HTMLButtonElement>('.send')!.click();
    expect(answer).toHaveBeenCalledWith({ score: 1, comment: '' });
  });

  it('shows a friendly state when the API is down', async () => {
    const fixture = TestBed.createComponent(Shell);
    fixture.detectChanges();
    TestBed.inject(HttpTestingController).expectOne('/health').flush(null, { status: 502, statusText: 'Bad Gateway' });
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('[role="status"]').textContent).toContain('API no disponible');
    expect(fixture.nativeElement.querySelector('.account').getAttribute('aria-label')).toContain('API no disponible');
  });
});
