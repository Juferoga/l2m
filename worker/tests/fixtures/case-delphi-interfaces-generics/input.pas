program Interfaces;

uses
  SysUtils;

type
  ITarifa = interface
    ['{6B1D3A52-1F2E-4C1B-9E1A-2B7C5D9E0F11}']
    function Calcular(Monto: Integer): Integer;
    function Nombre: string;
  end;

  TTarifaFija = class(TInterfacedObject, ITarifa)
  private
    FValor: Integer;
    function Nombre: string;
  public
    constructor Create(AValor: Integer);
    function Calcular(Monto: Integer): Integer;
  end;

  TTarifaPorcentual = class(TInterfacedObject, ITarifa)
  private
    FPorcentaje: Integer;
  public
    constructor Create(APorcentaje: Integer);
    function Calcular(Monto: Integer): Integer;
    function Nombre: string;
  end;

  TPar<T> = class
  private
    FPrimero: T;
    FSegundo: T;
  public
    constructor Create(APrimero, ASegundo: T);
    function Primero: T;
    function Segundo: T;
    procedure Intercambiar;
  end;

  TCaja<T> = class
  private
    FValor: T;
    FUsos: Integer;
  public
    procedure Guardar(AValor: T);
    function Sacar: T;
    property Usos: Integer read FUsos;
  end;

constructor TTarifaFija.Create(AValor: Integer);
begin
  inherited Create;
  FValor := AValor;
end;

function TTarifaFija.Calcular(Monto: Integer): Integer;
begin
  Result := Monto + FValor;
end;

function TTarifaFija.Nombre: string;
begin
  Result := 'fija';
end;

constructor TTarifaPorcentual.Create(APorcentaje: Integer);
begin
  inherited Create;
  FPorcentaje := APorcentaje;
end;

function TTarifaPorcentual.Calcular(Monto: Integer): Integer;
begin
  Result := Monto + (Monto * FPorcentaje) div 100;
end;

function TTarifaPorcentual.Nombre: string;
begin
  Result := 'porcentual ' + IntToStr(FPorcentaje) + '%';
end;

constructor TPar<T>.Create(APrimero, ASegundo: T);
begin
  inherited Create;
  FPrimero := APrimero;
  FSegundo := ASegundo;
end;

function TPar<T>.Primero: T;
begin
  Result := FPrimero;
end;

function TPar<T>.Segundo: T;
begin
  Result := FSegundo;
end;

procedure TPar<T>.Intercambiar;
var
  Temporal: T;
begin
  Temporal := FPrimero;
  FPrimero := FSegundo;
  FSegundo := Temporal;
end;

procedure TCaja<T>.Guardar(AValor: T);
begin
  FValor := AValor;
  FUsos := FUsos + 1;
end;

function TCaja<T>.Sacar: T;
begin
  Result := FValor;
end;

function Aplicar(Tarifa: ITarifa; Monto: Integer): string;
begin
  Result := Tarifa.Nombre + ': ' + IntToStr(Tarifa.Calcular(Monto));
end;

var
  Tarifa: ITarifa;
  Montos: TPar<Integer>;
  Nombres: TPar<string>;
  Caja: TCaja<Double>;

begin
  Tarifa := TTarifaFija.Create(1500);
  WriteLn(Aplicar(Tarifa, 20000));
  Tarifa := TTarifaPorcentual.Create(19);
  WriteLn(Aplicar(Tarifa, 20000));
  WriteLn(Tarifa.Nombre);

  Montos := TPar<Integer>.Create(120, 45);
  WriteLn('Par: ', Montos.Primero, ' y ', Montos.Segundo);
  Montos.Intercambiar;
  WriteLn('Intercambiado: ', Montos.Primero, ' y ', Montos.Segundo);
  WriteLn('Suma: ', Montos.Primero + Montos.Segundo);

  Nombres := TPar<string>.Create('ana', 'luis');
  Nombres.Intercambiar;
  WriteLn(Nombres.Primero + ' antes que ' + Nombres.Segundo);

  Caja := TCaja<Double>.Create;
  Caja.Guardar(12.5);
  Caja.Guardar(Caja.Sacar * 2);
  WriteLn('Caja: ', FloatToStr(Caja.Sacar), ' en ', Caja.Usos, ' usos');

  Montos.Free;
  Nombres.Free;
  Caja.Free;
end.
