unit Ahorros;
interface
uses Base;
type
  TAhorro = class(TCuenta)
  public
    function Saldo: TImporte; override;
  end;
function Nueva: TCuenta;
implementation
function TAhorro.Saldo: TImporte;
var M: TMovimiento;
begin
  M.Importe := inherited Saldo + 4;
  Result := M.Importe;
end;
function Nueva: TCuenta;
begin
  Result := TAhorro.Create;
end;
end.
