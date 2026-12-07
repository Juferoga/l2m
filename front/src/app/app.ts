import { ChangeDetectionStrategy, Component, afterNextRender, inject } from '@angular/core';
import { RouterOutlet } from '@angular/router';
import { Favicon } from './core/favicon';

@Component({
  selector: 'mg-root',
  imports: [RouterOutlet],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '<router-outlet />',
})
export class App {
  constructor() {
    const favicon = inject(Favicon);
    afterNextRender(() => favicon.start());
  }
}
