unit Base;
interface
type
  TImporte = Integer;
  TMovimiento = record
    Importe: TImporte;
  end;
  TCuenta = class
  public
    function Saldo: TImporte; virtual;
  end;
function Leer(C: TCuenta): TImporte;
implementation
function TCuenta.Saldo: TImporte;
begin
  Result := 3;
end;
function Leer(C: TCuenta): TImporte;
begin
  Result := C.Saldo;
end;
end.
