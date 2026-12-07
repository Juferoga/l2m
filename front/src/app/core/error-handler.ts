import { ErrorHandler, Injectable, Injector, inject } from '@angular/core';
import { Telemetry } from './telemetry';

@Injectable()
export class TelemetryErrorHandler extends ErrorHandler {
  private readonly injector = inject(Injector);

  override handleError(error: unknown): void {
    this.injector.get(Telemetry).error(error);
    super.handleError(error);
  }
}
