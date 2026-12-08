import { ChangeDetectionStrategy, Component, afterNextRender, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Favicon } from './core/favicon';
import { BrandLoader } from './shared/brand-loader';

@Component({
  selector: 'mg-root',
  imports: [RouterOutlet, BrandLoader],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '<router-outlet /><mg-brand-loader />',
})
export class App {
  constructor() {
    const favicon = inject(Favicon);
    afterNextRender(() => favicon.start());
  }
}
