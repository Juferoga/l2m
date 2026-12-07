use serde::Serialize;

use crate::model::SourceLanguage;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub id: &'static str,
    pub source_language: SourceLanguage,
    pub title: &'static str,
    pub code: &'static str,
}

pub const CHALLENGE: &str =
    "IF AMOUNT > 0\n   DISPLAY \"VALID\"\nELSE\n   DISPLAY \"INVALID\"\nEND-IF\n";

pub const COBOL_PAYROLL: &str = "\
000100 IDENTIFICATION DIVISION.
000200 PROGRAM-ID. NOMINA-INTERES.
000300* CALCULO DE NOMINA E INTERES CON DATOS FICTICIOS
000400 DATA DIVISION.
000500 WORKING-STORAGE SECTION.
000600 01  WS-EMPLOYEE-NAME      PIC X(30) VALUE \"ANA PRUEBA\".
000700 01  WS-BASE-SALARY        PIC 9(7)V99 VALUE 2500000.00.
000800 01  WS-OVERTIME-HOURS     PIC 9(3) VALUE 12.
000900 01  WS-HOUR-RATE          PIC 9(5)V99 VALUE 15625.50.
001000 01  WS-GROSS-PAY          PIC 9(9)V99 VALUE ZERO.
001100 01  WS-DEDUCTION          PIC 9(7)V99 VALUE ZERO.
001200 01  WS-NET-PAY            PIC 9(9)V99 VALUE ZERO.
001300 01  WS-CATEGORY           PIC 9 VALUE 2.
001400     88  CAT-JUNIOR        VALUE 1.
001500     88  CAT-SENIOR        VALUE 2 3.
001600 01  WS-PRINCIPAL          PIC 9(9)V99 VALUE 1000000.00.
001700 01  WS-RATE               PIC 9V9999 VALUE 0.0125.
001800 01  WS-MONTH              PIC 99 VALUE ZERO.
001900 01  WS-INTEREST           PIC 9(7)V99 VALUE ZERO.
002000 PROCEDURE DIVISION.
002100 0000-MAIN.
002200     PERFORM 1000-PAYROLL
002300     PERFORM 2000-INTEREST
002400     DISPLAY \"PROCESO TERMINADO\"
002500     STOP RUN.
002600 1000-PAYROLL.
002700     COMPUTE WS-GROSS-PAY ROUNDED =
002800         WS-BASE-SALARY + WS-OVERTIME-HOURS * WS-HOUR-RATE
002900     EVALUATE WS-CATEGORY
003000         WHEN 1
003100             MOVE 50000 TO WS-DEDUCTION
003200         WHEN 2 THRU 3
003300             MOVE 120000 TO WS-DEDUCTION
003400         WHEN OTHER
003500             MOVE ZERO TO WS-DEDUCTION
003600     END-EVALUATE
003700     SUBTRACT WS-DEDUCTION FROM WS-GROSS-PAY GIVING WS-NET-PAY
003800     IF CAT-SENIOR
003900         DISPLAY \"EMPLEADO SENIOR: \" WS-EMPLOYEE-NAME
004000     END-IF
004100     DISPLAY \"NETO A PAGAR: \" WS-NET-PAY.
004200 2000-INTEREST.
004300     PERFORM VARYING WS-MONTH FROM 1 BY 1 UNTIL WS-MONTH > 12
004400         COMPUTE WS-INTEREST ROUNDED = WS-PRINCIPAL * WS-RATE
004500         ADD WS-INTEREST TO WS-PRINCIPAL
004600     END-PERFORM
004700     DISPLAY \"SALDO FINAL: \" WS-PRINCIPAL.
";

pub const COBOL_LEGACY: &str = "\
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CARTERA-LEGADO.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CLIENTES ASSIGN TO \"CLIENTES.DAT\".
       DATA DIVISION.
       FILE SECTION.
       FD  CLIENTES.
       01  REG-CLIENTE              PIC X(80).
       WORKING-STORAGE SECTION.
           COPY PARAMETROS.
       01  WS-ACCOUNT-ID            PIC 9(8) VALUE 12345678.
       01  WS-BALANCE               PIC S9(9)V99 VALUE ZERO.
       01  WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
       01  WS-MONTHLY-TOTALS.
           05  WS-MONTH-TOTAL       PIC 9(7)V99 OCCURS 12 TIMES.
       01  WS-INDEX                 PIC 99 VALUE 1.
       01  WS-STATUS                PIC X(2) VALUE \"00\".
       PROCEDURE DIVISION.
       MAIN-LOGIC.
           OPEN INPUT CLIENTES
           EXEC SQL
               SELECT SALDO INTO :WS-BALANCE
               FROM CUENTAS WHERE ID = :WS-ACCOUNT-ID
           END-EXEC
           IF WS-BALANCE < 0
               GO TO ERROR-EXIT
           END-IF
           MOVE WS-BALANCE TO WS-MONTH-TOTAL (WS-INDEX)
           DISPLAY \"SALDO CUENTA \" WS-ACCOUNT-ID \": \" WS-BALANCE
           CLOSE CLIENTES
           STOP RUN.
       ERROR-EXIT.
           DISPLAY \"SALDO NEGATIVO EN CUENTA \" WS-ACCOUNT-ID
           MOVE \"99\" TO WS-STATUS
           STOP RUN.
";

pub const DELPHI_PROGRAM: &str = "\
program Inventario;

{$APPTYPE CONSOLE}

uses
  SysUtils;

const
  MaxItems = 5;
  TaxRate = 0.19;

var
  Prices: array[1..MaxItems] of Currency;
  Stock: array[1..MaxItems] of Integer;
  I, Total: Integer;
  Amount: Currency;
  Level: string;

function ItemValue(Price: Currency; Qty: Integer): Currency;
begin
  Result := Price * Qty;
end;

function Classify(Units: Integer): string;
begin
  case Units of
    0: Result := 'AGOTADO';
    1..10: Result := 'BAJO';
    11, 12, 13, 14, 15: Result := 'MEDIO';
  else
    Result := 'ALTO';
  end;
end;

procedure Report(const Name: string; Value: Currency);
begin
  WriteLn(Name, ': ', Value:0:2);
end;

begin
  for I := 1 to MaxItems do
  begin
    Prices[I] := 1250.50 * I;
    Stock[I] := I * 4;
  end;
  Total := 0;
  Amount := 0;
  I := 1;
  while I <= MaxItems do
  begin
    Amount := Amount + ItemValue(Prices[I], Stock[I]);
    Inc(Total, Stock[I]);
    Inc(I);
  end;
  repeat
    Dec(I);
  until I <= 1;
  Level := Classify(Total);
  WriteLn(Format('Unidades: %d (%s)', [Total, Level]));
  Report('Valor inventario', Amount);
  if Amount > 50000 then
    WriteLn('Inventario alto con impuesto: ', FormatFloat('0.00', Amount * (1 + TaxRate)))
  else
    WriteLn('Inventario normal');
end.
";

pub const DELPHI_POINTERS: &str = "\
program Punteros;

type
  PNode = ^TNode;
  TNode = record
    Value: Integer;
    Next: PNode;
  end;
  TCounter = class
    Count: Integer;
    procedure Increment;
  end;

var
  Head: PNode;
  Counter: TCounter;
  Total: Integer;

procedure TCounter.Increment;
begin
  Inc(Count);
end;

begin
  Total := 0;
  New(Head);
  Head^.Value := 42;
  with Head^ do
    Value := Value + 1;
  Counter := TCounter.Create;
  Counter.Increment;
  Total := Total + 1;
  asm
    nop
  end;
  WriteLn('Total: ', Total);
  Dispose(Head);
end.
";

pub const DELPHI_UNIT: &str = "\
unit Cuotas;

interface

function MonthlyPayment(Principal: Currency; Months: Integer): Currency;
function IsEligible(Score: Integer): Boolean;

implementation

const
  BaseFee = 15000;

function MonthlyPayment(Principal: Currency; Months: Integer): Currency;
begin
  if Months <= 0 then
    Exit(0);
  Result := Principal / Months + BaseFee;
end;

function IsEligible(Score: Integer): Boolean;
begin
  Result := (Score >= 650) and (Score <= 850);
end;

end.
";

pub const SAMPLES: &[Sample] = &[
    Sample {
        id: "cobol-desafio",
        source_language: SourceLanguage::Cobol,
        title: "Desafío: IF / DISPLAY",
        code: CHALLENGE,
    },
    Sample {
        id: "cobol-nomina-interes",
        source_language: SourceLanguage::Cobol,
        title: "COBOL: nómina e interés compuesto",
        code: COBOL_PAYROLL,
    },
    Sample {
        id: "cobol-legado-goto-sql",
        source_language: SourceLanguage::Cobol,
        title: "COBOL: GO TO, EXEC SQL, COPY y archivos",
        code: COBOL_LEGACY,
    },
    Sample {
        id: "delphi-inventario",
        source_language: SourceLanguage::Delphi,
        title: "Delphi: rutinas, case y ciclos",
        code: DELPHI_PROGRAM,
    },
    Sample {
        id: "delphi-punteros-with",
        source_language: SourceLanguage::Delphi,
        title: "Delphi: punteros, with, clases y asm",
        code: DELPHI_POINTERS,
    },
    Sample {
        id: "delphi-unit-cuotas",
        source_language: SourceLanguage::Delphi,
        title: "Delphi: unit con funciones públicas",
        code: DELPHI_UNIT,
    },
];

pub fn samples_json() -> String {
    serde_json::to_string(SAMPLES).unwrap_or_else(|_| "[]".to_string())
}
