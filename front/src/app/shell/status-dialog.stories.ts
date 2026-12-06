import { HttpErrorResponse, type HttpInterceptorFn, HttpResponse, provideHttpClient, withInterceptors } from '@angular/common/http';
import { applicationConfig } from '@storybook/angular-vite';
import { NEVER, of, throwError } from 'rxjs';
import preview from '../../../.storybook/preview';
import type { Health } from '../core/models';
import { StatusDialog } from './status-dialog';

const respond = (health: Health): HttpInterceptorFn => () => of(new HttpResponse({ status: 200, body: health }));

const fail: HttpInterceptorFn = (request) =>
  throwError(() => new HttpErrorResponse({ status: 502, statusText: 'Bad Gateway', url: request.url }));

const hang: HttpInterceptorFn = () => NEVER;

const backend = (interceptor: HttpInterceptorFn) => applicationConfig({ providers: [provideHttpClient(withInterceptors([interceptor]))] });

const meta = preview.meta({
  title: 'Componentes/Estado del sistema',
  component: StatusDialog,
  render: () => ({
    template: `
      <mg-status-dialog
        style="width: 420px; max-width: 100%; background: var(--mat-sys-surface); outline: 1px solid #0e0e0e; box-shadow: 8px 8px 0 rgb(14 14 14 / 12%)"
      />
    `,
  }),
});

export const EnLinea = meta.story({
  name: 'En línea',
  decorators: [backend(respond({ status: 'ok', db: true, cache: true, workers: 3 }))],
});

export const Degradada = meta.story({
  decorators: [backend(respond({ status: 'degraded', db: true, cache: false, workers: 1 }))],
});

export const SinRespuesta = meta.story({ decorators: [backend(fail)] });

export const Verificando = meta.story({ decorators: [backend(hang)] });
