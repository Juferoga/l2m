unit Tarifas;

interface

function Gmf(Valor: Integer): Integer;
function Exento(Valor, Tope: Integer): Boolean;

implementation

function Gmf(Valor: Integer): Integer;
begin
  Result := Valor * 4 div 1000;
end;

function Exento(Valor, Tope: Integer): Boolean;
begin
  Result := Valor <= Tope;
end;

end.
