program FueraDeAlcance;

type
  IFigura = interface
    function Area: Integer;
  end;

  TContador = class
  private
    FValor: Integer;
  public
    constructor Create(Inicial: Integer);
    procedure Sumar(N: Integer); overload;
    procedure Sumar(N, M: Integer); overload;
    class function Nuevo: TContador;
    function Valor: Integer;
  end;

constructor TContador.Create(Inicial: Integer);
begin
  FValor := Inicial;
end;

procedure TContador.Sumar(N: Integer);
begin
  FValor := FValor + N;
end;

procedure TContador.Sumar(N, M: Integer);
begin
  FValor := FValor + N + M;
end;

class function TContador.Nuevo: TContador;
begin
  Result := TContador.Create(0);
end;

function TContador.Valor: Integer;
begin
  Result := FValor;
end;

var
  C: TContador;

begin
  C := TContador.Create(10);
  C.Sumar(5);
  WriteLn(C.Valor);
  C.Free;
end.
