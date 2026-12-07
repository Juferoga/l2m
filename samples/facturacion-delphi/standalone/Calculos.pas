program Calculos;

uses
  SysUtils;

var
  Base, Cantidad, Residuo: Integer;
  Precio, Total: Double;
  Valor: Currency;

begin
  Base := 17;
  Cantidad := 5;
  Residuo := Base mod Cantidad;
  WriteLn('Division entera: ', Base div Cantidad);
  WriteLn('Residuo: ', Residuo);
  Precio := 1999.99;
  Total := Precio * Cantidad;
  WriteLn('Total: ', Total:0:2);
  WriteLn('Promedio: ', Total / 3:0:4);
  Valor := 0.1 + 0.2;
  WriteLn('Suma decimal: ', Valor:0:2);
  Total := 0.1 + 0.2;
  WriteLn('Suma flotante: ', FloatToStr(Total));
  WriteLn('Redondeo: ', Round(2.5), ' ', Round(3.5));
end.
