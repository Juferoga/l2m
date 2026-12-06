import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

@Component({
  selector: 'mg-brand',
  imports: [RouterLink],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <a class="brand" [routerLink]="link()" [attr.aria-label]="'Legacy2Modern, ir a ' + destination()">
      <svg class="mark" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M2 9h5l4-4h11M2 4h5l4 8h11M2 15h5l4 4h11" />
      </svg>
      <span>Legacy2Modern</span>
    </a>
  `,
  styles: `
    :host {
      display: inline-flex;
      view-transition-name: brand;
    }

    .brand {
      display: inline-flex;
      align-items: center;
      gap: 10px;
      color: inherit;
      font: 600 18px/1 var(--mat-sys-body-medium-font);
      letter-spacing: -0.02em;
      text-decoration: none;
    }

    .brand:focus-visible {
      outline: 2px solid currentColor;
      outline-offset: 4px;
    }

    .mark {
      width: 24px;
      height: 24px;
      fill: none;
      stroke: currentColor;
      stroke-width: 2;
      stroke-linejoin: round;
    }
  `,
})
export class Brand {
  readonly link = input('/');
  readonly destination = input('inicio');
}
