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
