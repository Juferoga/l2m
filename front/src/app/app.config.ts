import { provideHttpClient, withFetch, withInterceptors } from '@angular/common/http';
import { ApplicationConfig, ErrorHandler, inject, provideAppInitializer, provideBrowserGlobalErrorListeners } from '@angular/core';
import { MatIconRegistry } from '@angular/material/icon';
import { MatPaginatorIntl } from '@angular/material/paginator';
import { type ActivatedRouteSnapshot, TitleStrategy, provideRouter, withComponentInputBinding, withInMemoryScrolling, withViewTransitions } from '@angular/router';
import { routes } from './app.routes';
import { Analytics } from './core/analytics';
import { devInterceptors } from './core/dev-interceptors';
import { TelemetryErrorHandler } from './core/error-handler';
import { outcomeInterceptor } from './core/outcome-interceptor';
import { PageTitle } from './core/page-title';
import { SpanishPaginatorIntl } from './core/paginator-intl';
import { sessionInterceptor } from './core/session-interceptor';
import { Telemetry } from './core/telemetry';
import { timingInterceptor } from './core/timing-interceptor';

const isScene = (snapshot: ActivatedRouteSnapshot) => snapshot.firstChild?.data['scene'] === true;

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    provideRouter(
      routes,
      withComponentInputBinding(),
      withInMemoryScrolling({ scrollPositionRestoration: 'top', anchorScrolling: 'enabled' }),
      withViewTransitions({
        onViewTransitionCreated: ({ transition, from, to }) => {
          if (!isScene(from) && !isScene(to)) transition.skipTransition();
        },
      }),
    ),
    provideHttpClient(withFetch(), withInterceptors([timingInterceptor, outcomeInterceptor, sessionInterceptor, ...devInterceptors])),
    { provide: MatPaginatorIntl, useClass: SpanishPaginatorIntl },
    { provide: TitleStrategy, useClass: PageTitle },
    { provide: ErrorHandler, useClass: TelemetryErrorHandler },
    provideAppInitializer(() => {
      inject(MatIconRegistry).setDefaultFontSetClass('material-symbols-outlined');
      inject(Telemetry).start();
      inject(Analytics).start();
    }),
  ],
};
