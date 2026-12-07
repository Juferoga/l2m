program Clases;

uses
  SysUtils;

type
  TCuenta = class
  private
    FTitular: string;
    FSaldo: Currency;
    FMovimientos: Integer;
    FTasa: Double;
    procedure Registrar(const Detalle: string);
    procedure SetTasa(Valor: Double);
    function GetEstado: string;
  public
    constructor Create(const ATitular: string; ASaldo: Currency);
    destructor Destroy; override;
    procedure Depositar(Monto: Currency);
    function Retirar(Monto: Currency): Boolean;
    function Resumen: string;
    property Titular: string read FTitular write FTitular;
    property Saldo: Currency read FSaldo;
    property Movimientos: Integer read FMovimientos;
    property Tasa: Double read FTasa write SetTasa;
    property Estado: string read GetEstado;
  end;

  TCuentaAhorro = class(TCuenta)
  private
    FMeta: Currency;
  public
    constructor Create(const ATitular: string; ASaldo, AMeta: Currency);
    function Resumen: string;
    function Faltante: Currency;
    property Meta: Currency read FMeta write FMeta;
  end;

  TNodo = class
  private
    FValor: Integer;
    FSiguiente: TNodo;
  public
    constructor Create(AValor: Integer);
    property Valor: Integer read FValor;
    property Siguiente: TNodo read FSiguiente write FSiguiente;
  end;

constructor TCuenta.Create(const ATitular: string; ASaldo: Currency);
begin
  inherited Create;
  FTitular := ATitular;
  FSaldo := ASaldo;
  FMovimientos := 0;
  FTasa := 0.5;
  WriteLn('Cuenta abierta: ', FTitular);
end;

destructor TCuenta.Destroy;
begin
  WriteLn('Cuenta cerrada: ', FTitular);
  inherited Destroy;
end;

procedure TCuenta.Registrar(const Detalle: string);
begin
  Inc(FMovimientos);
  WriteLn('  [', FMovimientos, '] ', Detalle);
end;

procedure TCuenta.SetTasa(Valor: Double);
begin
  if Valor < 0 then
    FTasa := 0
  else if Valor > 10 then
    FTasa := 10
  else
    FTasa := Valor;
end;

function TCuenta.GetEstado: string;
begin
  if FSaldo > 1000 then
    Result := 'holgada'
  else if FSaldo > 0 then
    Result := 'ajustada'
  else
    Result := 'sin fondos';
end;

procedure TCuenta.Depositar(Monto: Currency);
begin
  FSaldo := FSaldo + Monto;
  Registrar('deposito ' + FormatFloat('0.00', Monto));
end;

function TCuenta.Retirar(Monto: Currency): Boolean;
begin
  if Monto > FSaldo then
  begin
    Registrar('retiro rechazado ' + FormatFloat('0.00', Monto));
    Result := False;
    Exit;
  end;
  FSaldo := FSaldo - Monto;
  Registrar('retiro ' + FormatFloat('0.00', Monto));
  Result := True;
end;

function TCuenta.Resumen: string;
begin
  Result := FTitular + ' saldo=' + FormatFloat('0.00', FSaldo) + ' tasa=' + FloatToStr(FTasa);
end;

constructor TCuentaAhorro.Create(const ATitular: string; ASaldo, AMeta: Currency);
begin
  inherited Create(ATitular, ASaldo);
  FMeta := AMeta;
  Tasa := 2.25;
end;

function TCuentaAhorro.Resumen: string;
begin
  Result := inherited Resumen + ' meta=' + FormatFloat('0.00', FMeta);
end;

function TCuentaAhorro.Faltante: Currency;
begin
  if Saldo >= FMeta then
    Result := 0
  else
    Result := FMeta - Saldo;
end;

constructor TNodo.Create(AValor: Integer);
begin
  inherited Create;
  FValor := AValor;
  FSiguiente := nil;
end;

var
  Cuenta: TCuenta;
  Ahorro: TCuentaAhorro;
  Primero, Actual, Nuevo: TNodo;
  Suma, I: Integer;

begin
  Cuenta := TCuenta.Create('Ana Ruiz', 1000.50);
  Cuenta.Depositar(250.25);
  if Cuenta.Retirar(5000) then
    WriteLn('Retiro aprobado')
  else
    WriteLn('Retiro denegado');
  Cuenta.Retirar(100.10);
  Cuenta.Titular := 'Ana M. Ruiz';
  Cuenta.Tasa := 99;
  WriteLn(Cuenta.Resumen);
  WriteLn('Movimientos: ', Cuenta.Movimientos);
  WriteLn('Estado: ', Cuenta.Estado);

  Ahorro := TCuentaAhorro.Create('Luis Mora', 300, 800.75);
  Ahorro.Depositar(99.99);
  WriteLn(Ahorro.Resumen);
  WriteLn('Faltante: ', Ahorro.Faltante:0:2);
  Ahorro.Meta := 350;
  WriteLn('Faltante: ', Ahorro.Faltante:0:2);
  Ahorro.Depositar(20);
  WriteLn('Estado: ', Ahorro.Estado, ' / faltante ', Ahorro.Faltante:0:2);
  Cuenta := Ahorro;
  WriteLn('Alias: ', Cuenta.Titular);

  Primero := TNodo.Create(10);
  Actual := Primero;
  for I := 2 to 4 do
  begin
    Nuevo := TNodo.Create(I * 10);
    Actual.Siguiente := Nuevo;
    Actual := Nuevo;
  end;
  Suma := 0;
  Actual := Primero;
  while Actual <> nil do
  begin
    Suma := Suma + Actual.Valor;
    Actual := Actual.Siguiente;
  end;
  WriteLn('Suma de la lista: ', Suma);
  if Primero.Siguiente.Siguiente.Siguiente.Siguiente = nil then
    WriteLn('Fin de la lista');
  Ahorro.Free;
end.
