unit Informes;

interface

procedure Encabezado(const Titulo: string);
function Estado(Saldo: Integer): string;

function TituloCuenta(const Tipo, Numero, Titular: string): string;

implementation

function TituloCuenta(const Tipo, Numero, Titular: string): string;
begin
  Result := Tipo + ' ' + Numero + ' de ' + Titular;
end;

procedure Encabezado(const Titulo: string);
begin
  WriteLn('== ', Titulo, ' ==');
end;

function Estado(Saldo: Integer): string;
begin
  if Saldo < 0 then
    Result := 'sobregirada'
  else if Saldo = 0 then
    Result := 'en cero'
  else
    Result := 'al dia';
end;

end.
