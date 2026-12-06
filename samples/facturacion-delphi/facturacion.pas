program Facturacion;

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
