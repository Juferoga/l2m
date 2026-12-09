program Beta;
uses Tipos;
var C: TCuenta;
begin
  C := TCuenta.Create;
  C.Saldo := 7;
  WriteLn('beta ', C.Descripcion, ' ', C.Saldo);
  C.Free;
end.
