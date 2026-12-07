import { Component } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Title } from '@angular/platform-browser';
import { type Route, Router, TitleStrategy, provideRouter } from '@angular/router';
import { routes } from '../app.routes';
import { PageTitle, SITE_NAME, canonicalUrl, pageTitle } from './page-title';

@Component({ template: '' })
class Blank {}

function titled(list: Route[]): Route[] {
  return list.flatMap((route) => [route, ...titled(route.children ?? [])]);
}

describe('pageTitle', () => {
  it('appends the site name to the page title', () => {
    expect(pageTitle('Migrar')).toBe('Migrar · Legacy2Modern');
    expect(pageTitle()).toBe(SITE_NAME);
    expect(pageTitle('')).toBe(SITE_NAME);
  });

  it('builds the canonical url without query or fragment', () => {
    expect(canonicalUrl('/')).toBe('https://l2m.juferoga.pro/');
    expect(canonicalUrl('/privacidad?x=1#y')).toBe('https://l2m.juferoga.pro/privacidad');
  });

  it('keeps route titles short and in Spanish', () => {
    const pages = titled(routes).filter((route) => route.loadComponent && route.path !== '');
    for (const route of pages) {
      expect(typeof route.title).toBe('string');
      expect(route.title).not.toContain(SITE_NAME);
    }
    expect(routes.find((route) => route.path === '' && route.pathMatch === 'full')?.title).toBeUndefined();
    expect(titled(routes).find((route) => route.path === 'migrar')?.title).toBe('Migrar');
    expect(titled(routes).find((route) => route.path === 'metricas')?.title).toBe('Métricas');
  });
});

describe('PageTitle', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [
        provideRouter([
          { path: '', pathMatch: 'full', component: Blank },
          { path: 'migrar', title: 'Migrar', component: Blank },
          { path: '', children: [{ path: 'reglas', title: 'Reglas', component: Blank }] },
        ]),
        { provide: TitleStrategy, useClass: PageTitle },
      ],
    });
  });

  it('sets the document title on each navigation', async () => {
    const router = TestBed.inject(Router);
    const title = TestBed.inject(Title);
    const canonical = document.createElement('link');
    canonical.rel = 'canonical';
    document.head.append(canonical);

    await router.navigateByUrl('/migrar');
    expect(title.getTitle()).toBe('Migrar · Legacy2Modern');
    expect(canonical.getAttribute('href')).toBe('https://l2m.juferoga.pro/migrar');

    await router.navigateByUrl('/reglas');
    expect(title.getTitle()).toBe('Reglas · Legacy2Modern');

    await router.navigateByUrl('/');
    expect(title.getTitle()).toBe('Legacy2Modern');
    expect(canonical.getAttribute('href')).toBe('https://l2m.juferoga.pro/');
    canonical.remove();
  });
});
