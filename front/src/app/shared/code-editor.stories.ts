import preview from '../../../.storybook/preview';
import { CodeEditor } from './code-editor';

const cobol = `       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALCINT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I                    PIC 9 VALUE ZERO.
       01  WS-TASA                 PIC 9V9999 VALUE ZERO.
       PROCEDURE DIVISION USING TABLA-SOCIOS.
       0000-CALCULO.
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > NUM-SOCIOS
              IF SOC-AHORRO (WS-I) > TOPE-PREFERENTE
                 MOVE TASA-PREFERENTE TO WS-TASA
              ELSE
                 MOVE TASA-MENSUAL TO WS-TASA
              END-IF
              COMPUTE SOC-INTERES (WS-I) ROUNDED =
                  SOC-AHORRO (WS-I) * WS-TASA
           END-PERFORM
           GOBACK.`;

const delphi = `unit Impuestos;

interface

const
  TasaIva = 0.19;

function CalcularIva(Base: Currency): Currency;

implementation

function CalcularIva(Base: Currency): Currency;
begin
  Result := Base * TasaIva;
end;

end.`;

const java = `package co.migrador.cooperativa;

import java.math.BigDecimal;
import java.math.RoundingMode;

public class CalcInt {
    public void calculo(List<Socio> socios, Params params) {
        for (Socio socio : socios) {
            BigDecimal tasa = socio.ahorro().compareTo(params.topePreferente()) > 0
                ? params.tasaPreferente()
                : params.tasaMensual();
            socio.setInteres(socio.ahorro().multiply(tasa).setScale(2, RoundingMode.HALF_UP));
        }
    }
}`;

const meta = preview.meta({
  title: 'Componentes/Editor de código',
  component: CodeEditor,
  args: { label: 'Código origen', hint: 'Pega aquí el programa', language: 'text', readonly: false, value: '' },
  argTypes: {
    language: { control: 'select', options: ['text', 'cobol', 'delphi', 'java', 'node', 'python', 'go'] },
  },
  render: (args) => ({
    props: args,
    template: `
      <mg-code-editor
        style="max-width: 760px"
        [(value)]="value"
        [language]="language"
        [readonly]="readonly"
        [label]="label"
        [hint]="hint"
      />
    `,
  }),
});

export const Cobol = meta.story({ name: 'COBOL', args: { language: 'cobol', value: cobol } });

export const Delphi = meta.story({ args: { language: 'delphi', value: delphi } });

export const Java = meta.story({ args: { language: 'java', value: java, label: 'Código migrado' } });

export const SoloLectura = meta.story({ args: { language: 'java', value: java, label: 'Código migrado', readonly: true } });

export const Vacio = meta.story({ name: 'Vacío' });
