unit Tipos;
interface
type
  TCuenta = class
  public
    Saldo: Integer;
    function Descripcion: string; virtual;
  end;
implementation
function TCuenta.Descripcion: string;
begin
  Result := 'cuenta';
end;
end.
