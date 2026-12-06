import { ChangeDetectionStrategy, Component } from '@angular/core';
import preview from '../../.storybook/preview';

@Component({
  selector: 'mg-type-scale',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section>
      <p class="eyebrow">IBM Plex Sans</p>
      <h1>Código legado, migrado línea por línea.</h1>
      @for (level of levels; track level) {
        <div class="row">
          <code>{{ level }}</code>
          <span [style.font]="'var(--mat-sys-' + level + ')'">Convierte programas COBOL y Delphi a Java</span>
        </div>
      }
    </section>

    <section>
      <p class="eyebrow">JetBrains Mono</p>
      <div class="row">
        <code>.eyebrow</code>
        <p class="eyebrow">Estado del sistema</p>
      </div>
      <div class="row">
        <code>.status</code>
        <span class="status done">Completada</span>
      </div>
      <div class="row">
        <code>.pane-head</code>
        <span class="mono">VALIDA.cbl · 42 / 5.000 líneas</span>
      </div>
      <div class="row">
        <code>.line-link</code>
        <span><button type="button" class="line-link">12</button></span>
      </div>
    </section>
  `,
  styles: `
    :host {
      display: grid;
      gap: 40px;
      max-width: 860px;
    }

    section {
      display: grid;
      gap: 16px;
    }

    .row {
      display: grid;
      grid-template-columns: 160px 1fr;
      align-items: baseline;
      gap: 16px;
      padding-bottom: 12px;
      border-bottom: 1px solid var(--mat-sys-outline-variant);
    }

    code {
      color: var(--mat-sys-on-surface-variant);
      font: 12px/1.4 var(--mg-mono);
    }

    .row .eyebrow {
      margin: 0;
    }

    .mono {
      font: 12px/1.4 var(--mg-mono);
    }
  `,
})
class TypeScale {
  protected readonly levels = [
    'display-small',
    'headline-medium',
    'headline-small',
    'title-large',
    'title-medium',
    'body-large',
    'body-medium',
    'body-small',
    'label-large',
    'label-medium',
  ];
}

const meta = preview.meta({
  title: 'Fundamentos/Tipografía',
  component: TypeScale,
});

export const Escala = meta.story();
