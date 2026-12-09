program Alfa;
uses Tipos;
var C: TCuenta;
begin
  C := TCuenta.Create;
  C.Saldo := 5;
  WriteLn('alfa ', C.Descripcion, ' ', C.Saldo);
  C.Free;
end.
