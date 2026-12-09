program Banco;
uses Base, Ahorros;
var C: TCuenta;
begin
  C := Nueva;
  WriteLn(Leer(C));
  C.Free;
end.
