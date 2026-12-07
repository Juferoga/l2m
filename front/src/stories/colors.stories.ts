import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import preview from '../../.storybook/preview';

const read = (token: string) => getComputedStyle(document.documentElement).getPropertyValue(token).trim();

@Component({
  selector: 'mg-swatches',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ul>
      @for (token of tokens(); track token) {
        <li>
          <span class="chip" [style.background]="'var(' + token + ')'"></span>
          <code>{{ token }}</code>
          <span class="value">{{ value(token) }}</span>
        </li>
      }
    </ul>
  `,
  styles: `
    ul {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
      gap: 16px;
      margin: 0;
      padding: 0;
      list-style: none;
    }

    li {
      display: grid;
      gap: 4px;
    }

    .chip {
      height: 64px;
      border: 1px solid var(--mat-sys-outline-variant);
      border-radius: var(--mat-sys-corner-small);
    }

    code {
      font: 500 12px/1.4 var(--mg-mono);
    }

    .value {
      color: var(--mat-sys-on-surface-variant);
      font: 12px/1.4 var(--mg-mono);
      text-transform: uppercase;
    }
  `,
})
class Swatches {
  readonly tokens = input.required<string[]>();
  protected readonly value = read;
}

const sys = (names: string[]) => names.map((name) => `--mat-sys-${name}`);

const meta = preview.meta({
  title: 'Fundamentos/Colores',
  component: Swatches,
});

export const Tema = meta.story({
  args: {
    tokens: sys([
      'primary',
      'on-primary',
      'primary-container',
      'on-primary-container',
      'tertiary',
      'tertiary-container',
      'on-tertiary-container',
      'error',
      'error-container',
      'on-error-container',
    ]),
  },
});

export const Superficies = meta.story({
  args: {
    tokens: sys([
      'background',
      'surface',
      'surface-container-low',
      'surface-container',
      'surface-container-high',
      'surface-container-highest',
      'on-surface',
      'on-surface-variant',
      'outline',
      'outline-variant',
    ]),
  },
});

export const Estados = meta.story({
  args: { tokens: ['--mg-success', '--mg-success-container', '--mat-sys-tertiary', '--mat-sys-error'] },
});

export const Codigo = meta.story({
  name: 'Código',
  args: {
    tokens: [
      '--mg-code-bg',
      '--mg-code-line',
      '--mg-code-border',
      '--mg-code-text',
      '--mg-code-muted',
      '--mg-code-accent',
      '--mg-code-selection',
      '--mg-code-flash',
      '--mg-code-keyword',
      '--mg-code-string',
      '--mg-code-number',
      '--mg-code-type',
      '--mg-code-function',
      '--mg-code-invalid',
    ],
  },
});
