import { provideHttpClient } from '@angular/common/http';
import { provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { Login } from './login';

describe('Login', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()] });
  });

  function googleHref(volver?: string): string | null {
    const fixture = TestBed.createComponent(Login);
    if (volver !== undefined) fixture.componentRef.setInput('volver', volver);
    fixture.detectChanges();
    return (fixture.nativeElement as HTMLElement).querySelector('a.google')?.getAttribute('href') ?? null;
  }

  it('links to the proxy with the encoded return path', () => {
    expect(googleHref('/historial/proyectos?estado=done&x=1')).toBe('/oauth2/start?rd=%2Fhistorial%2Fproyectos%3Festado%3Ddone%26x%3D1');
    expect(googleHref('/reglas?regla=COBOL-MOVE#detalle')).toBe('/oauth2/start?rd=%2Freglas%3Fregla%3DCOBOL-MOVE%23detalle');
  });

  it('falls back to the app for missing or unsafe paths', () => {
    expect(googleHref()).toBe('/oauth2/start?rd=%2Fmigrar');
    expect(googleHref('//evil.example/x')).toBe('/oauth2/start?rd=%2Fmigrar');
    expect(googleHref('https://evil.example')).toBe('/oauth2/start?rd=%2Fmigrar');
  });
});
