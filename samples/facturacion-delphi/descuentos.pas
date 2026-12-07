unit Descuentos;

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
