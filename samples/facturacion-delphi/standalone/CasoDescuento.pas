program CasoDescuento;

uses
  SysUtils;

var
  Categoria: Integer;

function Descuento(Cat: Integer): Integer;
begin
  case Cat of
    1: Result := 0;
    2, 3: Result := 5;
    4..6: Result := 10;
  else
    Result := 20;
  end;
end;

function Clasificar(Valor: Double): string;
begin
  if Valor >= 100000 then
    Result := 'ALTO'
  else if Valor >= 10000 then
    Result := 'MEDIO'
  else
    Result := 'BAJO';
end;

procedure Mostrar(const Nombre: string; Pct: Integer);
begin
  WriteLn(Nombre, ': ', Pct, '%');
end;

begin
  for Categoria := 1 to 7 do
    Mostrar('Categoria ' + IntToStr(Categoria), Descuento(Categoria));
  WriteLn(Clasificar(5000), ' ', Clasificar(50000), ' ', Clasificar(500000));
end.
