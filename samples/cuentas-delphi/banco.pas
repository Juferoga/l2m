program Banco;

{$APPTYPE CONSOLE}

uses
  SysUtils, Tarifas, Informes, Cuentas;

var
  Lista: array[1..3] of TCuenta;
  Total: Integer;
  I: Integer;

procedure Retiro(C: TCuenta; Valor: Integer);
begin
  if C.Retirar(Valor) then
  begin
    WriteLn('  Retiro de ', Valor, ' en ', C.Numero, ' aprobado');
    if Exento(Valor, 100000) then
      WriteLn('  Exento de GMF')
    else
      WriteLn('  GMF: ', Gmf(Valor));
  end
  else
    WriteLn('  Retiro de ', Valor, ' en ', C.Numero, ' negado');
end;

procedure Listar;
var
  J: Integer;
begin
  for J := 1 to 3 do
    WriteLn(Lista[J].Resumen, ', ', Estado(Lista[J].Saldo));
end;

begin
  Lista[1] := TCuentaAhorros.Create('AH-001', 'Ana Ruiz', 1500000, 8);
  Lista[2] := TCuentaCorriente.Create('CC-002', 'Luis Pardo', 200000, 500000, 12000);
  Lista[3] := TCuenta.Create('BA-003', 'Marta Gil', 50000);
  Encabezado('Apertura');
  Listar;
  Encabezado('Movimientos');
  Lista[1].Consignar(250000);
  Retiro(Lista[1], 2000000);
  Retiro(Lista[2], 650000);
  Retiro(Lista[2], 100000);
  Lista[2].Consignar(30000);
  Retiro(Lista[3], 50000);
  Encabezado('Cierre de mes');
  Total := 0;
  for I := 1 to 3 do
  begin
    Lista[I].CerrarMes;
    Total := Total + Lista[I].Saldo;
  end;
  Listar;
  WriteLn('Saldo total del banco: ', Total);
  for I := 1 to 3 do
    Lista[I].Free;
end.
