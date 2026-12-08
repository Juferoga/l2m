import type { ProjectSample } from '../app/core/models';

export const PROJECT_SAMPLES: ProjectSample[] = [
  {
    id: 'cooperativa-cobol',
    sourceLanguage: 'cobol',
    title: 'Cooperativa ficticia: 4 programas COBOL con CALL USING y 2 copybooks',
    nivel: 'medio',
    cobertura: { go: 0.473, java: 0.473, node: 0.473, python: 0.473 },
    archivos: 6,
    lineas: 115,
    estado: 'ok',
    motor: '2.1.0',
    fecha: '2026-12-04',
    descargable: true,
    files: [
      {
        path: 'ALTASOC.cbl',
        content: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. ALTASOC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I                    PIC 9 VALUE ZERO.
       LINKAGE SECTION.
       COPY SOCIO.
       PROCEDURE DIVISION USING TABLA-SOCIOS.
       0000-ALTA.
           MOVE 1001 TO SOC-ID (1)
           MOVE "ANA FICTICIA" TO SOC-NOMBRE (1)
           MOVE "A" TO SOC-CATEGORIA (1)
           MOVE 850000.00 TO SOC-AHORRO (1)
           MOVE 1002 TO SOC-ID (2)
           MOVE "LUIS EJEMPLO" TO SOC-NOMBRE (2)
           MOVE "B" TO SOC-CATEGORIA (2)
           MOVE 1250000.50 TO SOC-AHORRO (2)
           MOVE 1003 TO SOC-ID (3)
           MOVE "MARTA DEMO" TO SOC-NOMBRE (3)
           MOVE "A" TO SOC-CATEGORIA (3)
           MOVE 99999.99 TO SOC-AHORRO (3)
           MOVE 1004 TO SOC-ID (4)
           MOVE "PEDRO PRUEBA" TO SOC-NOMBRE (4)
           MOVE "C" TO SOC-CATEGORIA (4)
           MOVE 2000000.00 TO SOC-AHORRO (4)
           MOVE 4 TO NUM-SOCIOS
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > NUM-SOCIOS
              DISPLAY "ALTA SOCIO " SOC-ID (WS-I) " " SOC-NOMBRE (WS-I)
           END-PERFORM
           GOBACK.
`,
      },
      {
        path: 'CALCINT.cbl',
        content: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALCINT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY PARAMS.
       01  WS-I                    PIC 9 VALUE ZERO.
       01  WS-TASA                 PIC 9V9999 VALUE ZERO.
       01  WS-INTERES-ED           PIC Z,ZZZ,ZZ9.99.
       LINKAGE SECTION.
       COPY SOCIO.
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
              MOVE SOC-INTERES (WS-I) TO WS-INTERES-ED
              DISPLAY "INTERES " SOC-ID (WS-I) ": " WS-INTERES-ED
           END-PERFORM
           GOBACK.
`,
      },
      {
        path: 'CIERRE.cbl',
        content: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. CIERRE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY PARAMS.
       01  WS-I                    PIC 9 VALUE ZERO.
       01  WS-NETO                 PIC S9(7)V99 VALUE ZERO.
       01  WS-TOTAL                PIC 9(9)V99 VALUE ZERO.
       01  WS-NETO-ED              PIC -Z,ZZZ,ZZ9.99.
       01  WS-TOTAL-ED             PIC ZZZ,ZZZ,ZZ9.99.
       01  WS-SEGMENTO             PIC X(10) VALUE SPACES.
       LINKAGE SECTION.
       COPY SOCIO.
       PROCEDURE DIVISION USING TABLA-SOCIOS.
       0000-CIERRE.
           DISPLAY "REPORTE DE CIERRE"
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > NUM-SOCIOS
              COMPUTE WS-NETO = SOC-AHORRO (WS-I) + SOC-INTERES (WS-I)
                  - CUOTA-MANEJO
              EVALUATE SOC-CATEGORIA (WS-I)
                 WHEN "A"
                    MOVE "ORO" TO WS-SEGMENTO
                 WHEN "B"
                    MOVE "PLATA" TO WS-SEGMENTO
                 WHEN OTHER
                    MOVE "BASICO" TO WS-SEGMENTO
              END-EVALUATE
              ADD WS-NETO TO WS-TOTAL
              MOVE WS-NETO TO WS-NETO-ED
              DISPLAY SOC-ID (WS-I) " " WS-SEGMENTO " " WS-NETO-ED
           END-PERFORM
           MOVE WS-TOTAL TO WS-TOTAL-ED
           DISPLAY "TOTAL NETO: " WS-TOTAL-ED
           GOBACK.
`,
      },
      {
        path: 'COOPMAIN.cbl',
        content: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. COOPMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY SOCIO.
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           DISPLAY "COOPERATIVA FICTICIA DE PRUEBA"
           INITIALIZE TABLA-SOCIOS
           CALL "ALTASOC" USING TABLA-SOCIOS
           CALL "CALCINT" USING TABLA-SOCIOS
           CALL "CIERRE" USING TABLA-SOCIOS
           DISPLAY "FIN DEL PROCESO"
           STOP RUN.
`,
      },
      {
        path: 'copy/PARAMS.cpy',
        content: `       01  PARAMETROS.
           05  TASA-MENSUAL        PIC 9V9999 VALUE 0.0125.
           05  TASA-PREFERENTE     PIC 9V9999 VALUE 0.0150.
           05  CUOTA-MANEJO        PIC 9(5)V99 VALUE 3500.00.
           05  TOPE-PREFERENTE     PIC 9(7)V99 VALUE 1000000.00.
`,
      },
      {
        path: 'copy/SOCIO.cpy',
        content: `       01  TABLA-SOCIOS.
           05  NUM-SOCIOS          PIC 9(2).
           05  SOCIO OCCURS 5 TIMES.
               10  SOC-ID          PIC 9(4).
               10  SOC-NOMBRE      PIC X(20).
               10  SOC-CATEGORIA   PIC X.
               10  SOC-AHORRO      PIC 9(7)V99.
               10  SOC-INTERES     PIC 9(7)V99.
`,
      },
    ],
  },
  {
    id: 'facturacion-delphi',
    sourceLanguage: 'delphi',
    title: 'Facturación ficticia: programa Delphi con dos units (uses)',
    nivel: 'basico',
    cobertura: { go: 0.9167, java: 0.9167, node: 0.9167, python: 0.9167 },
    archivos: 3,
    lineas: 113,
    estado: 'ok',
    motor: '2.1.0',
    fecha: '2026-12-04',
    descargable: true,
    files: [
      {
        path: 'descuentos.pas',
        content: `unit Descuentos;

interface

function PorcentajeDescuento(Categoria: Integer): Integer;
function AplicarDescuento(Valor: Currency; Categoria: Integer): Currency;
function NombreCategoria(Categoria: Integer): string;

implementation

function PorcentajeDescuento(Categoria: Integer): Integer;
begin
  case Categoria of
    1: Result := 0;
    2: Result := 5;
    3..4: Result := 10;
  else
    Result := 15;
  end;
end;

function AplicarDescuento(Valor: Currency; Categoria: Integer): Currency;
begin
  Result := Valor - Valor * PorcentajeDescuento(Categoria) / 100;
end;

function NombreCategoria(Categoria: Integer): string;
begin
  case Categoria of
    1: Result := 'General';
    2: Result := 'Frecuente';
    3, 4: Result := 'Mayorista';
  else
    Result := 'Especial';
  end;
end;

end.
`,
      },
      {
        path: 'facturacion.pas',
        content: `program Facturacion;

{$APPTYPE CONSOLE}

uses
  SysUtils, Impuestos, Descuentos;

const
  NumLineas = 4;

var
  Precios: array[1..NumLineas] of Currency;
  Cantidades: array[1..NumLineas] of Integer;
  Categorias: array[1..NumLineas] of Integer;
  I: Integer;
  Subtotal, Neto, Iva, TotalFactura: Currency;

function ValorLinea(Precio: Currency; Cantidad: Integer): Currency;
begin
  Result := Precio * Cantidad;
end;

begin
  Precios[1] := 12500.00;
  Precios[2] := 3999.90;
  Precios[3] := 150000.00;
  Precios[4] := 875.25;
  Cantidades[1] := 3;
  Cantidades[2] := 10;
  Cantidades[3] := 1;
  Cantidades[4] := 24;
  Categorias[1] := 1;
  Categorias[2] := 2;
  Categorias[3] := 4;
  Categorias[4] := 7;
  WriteLn('FACTURA DE PRUEBA - CLIENTE FICTICIO');
  TotalFactura := 0;
  for I := 1 to NumLineas do
  begin
    Subtotal := ValorLinea(Precios[I], Cantidades[I]);
    Neto := AplicarDescuento(Subtotal, Categorias[I]);
    Iva := CalcularIva(Neto);
    WriteLn('Linea ', I, ' ', NombreCategoria(Categorias[I]), ' dto ',
      PorcentajeDescuento(Categorias[I]), '% neto ', Neto:0:2, ' iva ', Iva:0:2);
    TotalFactura := TotalFactura + TotalConIva(Neto);
  end;
  WriteLn('Total factura: ', TotalFactura:0:2);
  if TotalFactura > 200000 then
    WriteLn('Requiere aprobacion')
  else
    WriteLn('Aprobacion automatica');
end.
`,
      },
      {
        path: 'impuestos.pas',
        content: `unit Impuestos;

interface

const
  TasaIva = 0.19;

function CalcularIva(Base: Currency): Currency;
function TotalConIva(Base: Currency): Currency;

implementation

function CalcularIva(Base: Currency): Currency;
begin
  Result := Base * TasaIva;
end;

function TotalConIva(Base: Currency): Currency;
begin
  Result := Base + CalcularIva(Base);
end;

end.
`,
      },
    ],
  },
  {
    id: 'repo-cobol-saludo',
    sourceLanguage: 'cobol',
    title: 'Saludo y contador en COBOL',
    nivel: 'basico',
    cobertura: { go: 1, java: 1, node: 1, python: 1, rust: 1 },
    estado: 'ok',
    motor: '3.0.0',
    fecha: '2026-12-05',
    github: 'https://github.com/ejemplo/cobol-abierto/tree/3f2a9c1d8e7b6a5f4e3d2c1b0a9f8e7d6c5b4a39/curso',
    descargable: false,
    origen: {
      repo: 'ejemplo/cobol-abierto',
      commit: '3f2a9c1d8e7b6a5f4e3d2c1b0a9f8e7d6c5b4a39',
      url: 'https://github.com/ejemplo/cobol-abierto/tree/3f2a9c1d8e7b6a5f4e3d2c1b0a9f8e7d6c5b4a39/curso',
      licencia: 'Apache-2.0',
      ruta: 'curso',
    },
    archivos: 1,
    lineas: 14,
    files: [
      {
        path: 'SALUDO.cbl',
        content: `       IDENTIFICATION DIVISION.
       PROGRAM-ID. SALUDO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-CONTADOR PIC 9(2) VALUE ZERO.
       PROCEDURE DIVISION.
       0000-INICIO.
           PERFORM 3 TIMES
               ADD 1 TO WS-CONTADOR
               DISPLAY 'HOLA ' WS-CONTADOR
           END-PERFORM
           STOP RUN.
       END PROGRAM SALUDO.
`,
      },
    ],
  },
  {
    id: 'repo-delphi-colores',
    sourceLanguage: 'delphi',
    title: 'Colores de consola en Delphi',
    nivel: 'medio',
    cobertura: { go: 0.3214, java: 0.3214, node: 0.3214, python: 0.3214, rust: 0.3214 },
    estado: 'ok',
    motor: '3.0.0',
    fecha: '2026-12-05',
    descargable: false,
    origen: {
      repo: 'ejemplo/delphi-abierto',
      commit: 'a1b2c3d4e5f60718293a4b5c6d7e8f9012345678',
      url: 'https://github.com/ejemplo/delphi-abierto/tree/a1b2c3d4e5f60718293a4b5c6d7e8f9012345678/consola',
      licencia: 'MIT',
      ruta: 'consola',
    },
    archivos: 1,
    lineas: 11,
    files: [
      {
        path: 'Colores.dpr',
        content: `program Colores;

{$APPTYPE CONSOLE}

var
  Indice: Integer;
begin
  for Indice := 1 to 3 do
    WriteLn('Color ', Indice);
end.
`,
      },
    ],
  },
];
