import { MatIconModule } from '@angular/material/icon';
import { moduleMetadata } from '@storybook/angular-vite';
import preview from '../../.storybook/preview';
import { CodeEditor } from '../app/shared/code-editor';

const source = `       IDENTIFICATION DIVISION.
       PROGRAM-ID. VALIDA.
       PROCEDURE DIVISION.
           IF WS-MONTO > 0
              MOVE "S" TO WS-VALIDO
           ELSE
              MOVE "N" TO WS-VALIDO
           END-IF
           GOBACK.`;

const target = `public class Valida {
    public String valida(BigDecimal monto) {
        if (monto.signum() > 0) {
            return "S";
        }
        return "N";
    }
}`;

const meta = preview.meta({
  title: 'Fundamentos/Mesa de trabajo',
  decorators: [moduleMetadata({ imports: [CodeEditor, MatIconModule] })],
});

export const DosPaneles = meta.story({
  render: () => ({
    props: { source, target },
    template: `
      <section class="workbench" aria-label="Editores">
        <div class="pane">
          <header class="pane-head">
            <span class="lang">COBOL</span>
            <span class="file-name">VALIDA.cbl</span>
            <span class="meta">9 / 5000 líneas · 214 B</span>
          </header>
          <mg-code-editor style="height: 320px; border: 0; border-radius: 0" [value]="source" language="cobol" label="Código COBOL de entrada" />
        </div>
        <div class="pane">
          <header class="pane-head">
            <span class="lang">Java Spring Boot</span>
            <span class="file-name">Valida.java</span>
            <span class="tools">
              <button type="button" class="tool" aria-label="Copiar código generado"><mat-icon>content_copy</mat-icon></button>
              <button type="button" class="tool" aria-label="Descargar código generado"><mat-icon>download</mat-icon></button>
            </span>
          </header>
          <mg-code-editor style="height: 320px; border: 0; border-radius: 0" [value]="target" language="java" [readonly]="true" label="Código Java generado" />
        </div>
      </section>
    `,
  }),
});
