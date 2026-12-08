import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';

export interface ModeLink {
  path: string;
  label: string;
}

export const MIGRATE_MODES: readonly ModeLink[] = [
  { path: '/migrar', label: 'Archivo' },
  { path: '/migrar/proyecto', label: 'Proyecto' },
];

export const HISTORY_MODES: readonly ModeLink[] = [
  { path: '/historial', label: 'Archivos' },
  { path: '/historial/proyectos', label: 'Proyectos' },
];

@Component({
  selector: 'mg-mode-switch',
  imports: [RouterLink, RouterLinkActive],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <nav [attr.aria-label]="label()">
      @for (link of links(); track link.path) {
        <a [routerLink]="link.path" routerLinkActive="active" [routerLinkActiveOptions]="{ exact: true }" ariaCurrentWhenActive="page">{{ link.label }}</a>
      }
    </nav>
  `,
  styles: `
    nav {
      display: inline-flex;
      height: 40px;
      border: 1px solid var(--mg-ink);
      border-radius: 2px;
      overflow: hidden;
    }

    a {
      display: flex;
      align-items: center;
      padding: 0 16px;
      color: inherit;
      font: 500 14px var(--mat-sys-body-medium-font);
      text-decoration: none;
    }

    a + a {
      border-left: 1px solid var(--mg-ink);
    }

    a:hover:not(.active) {
      background: var(--mat-sys-surface-container);
    }

    a.active {
      background: var(--mg-ink);
      color: #ffffff;
    }

    a:focus-visible {
      outline: 2px solid var(--mg-ink);
      outline-offset: 2px;
    }
  `,
})
export class ModeSwitch {
  readonly links = input.required<readonly ModeLink[]>();
  readonly label = input('Modo');
}
