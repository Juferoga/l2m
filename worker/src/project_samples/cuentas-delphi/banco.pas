program Banco;

{$APPTYPE CONSOLE}

uses
  SysUtils, Tarifas, Informes;

type
  TCuenta = class
  private
    FNumero: string;
    FTitular: string;
  protected
    FSaldo: Integer;
    FMovimientos: Integer;
  public
    constructor Create(const ANumero, ATitular: string; ASaldo: Integer);
    procedure Consignar(Valor: Integer);
    function Retirar(Valor: Integer): Boolean; virtual;
    function Disponible: Integer; virtual;
    procedure CerrarMes; virtual;
    function Tipo: string; virtual;
    function Resumen: string;
    property Numero: string read FNumero;
    property Saldo: Integer read FSaldo;
  end;

  TCuentaAhorros = class(TCuenta)
  private
    FTasaPorMil: Integer;
  public
    constructor Create(const ANumero, ATitular: string; ASaldo, ATasaPorMil: Integer);
    procedure CerrarMes; override;
    function Tipo: string; override;
  end;

  TCuentaCorriente = class(TCuenta)
  private
    FCupo: Integer;
    FCuota: Integer;
  public
    constructor Create(const ANumero, ATitular: string; ASaldo, ACupo, ACuota: Integer);
    function Retirar(Valor: Integer): Boolean; override;
    function Disponible: Integer; override;
    procedure CerrarMes; override;
    function Tipo: string; override;
  end;

constructor TCuenta.Create(const ANumero, ATitular: string; ASaldo: Integer);
begin
  inherited Create;
  FNumero := ANumero;
  FTitular := ATitular;
  FSaldo := ASaldo;
  FMovimientos := 0;
end;

procedure TCuenta.Consignar(Valor: Integer);
begin
  FSaldo := FSaldo + Valor;
  FMovimientos := FMovimientos + 1;
end;

function TCuenta.Retirar(Valor: Integer): Boolean;
begin
  Result := Valor <= Disponible;
  if Result then
  begin
    FSaldo := FSaldo - Valor;
    FMovimientos := FMovimientos + 1;
  end;
end;

function TCuenta.Disponible: Integer;
begin
  Result := FSaldo;
end;

procedure TCuenta.CerrarMes;
begin
  FMovimientos := 0;
end;

function TCuenta.Tipo: string;
begin
  Result := 'Cuenta';
end;

function TCuenta.Resumen: string;
begin
  Result := Tipo + ' ' + FNumero + ' de ' + FTitular + ': saldo ' + IntToStr(FSaldo) +
    ', disponible ' + IntToStr(Disponible);
end;

constructor TCuentaAhorros.Create(const ANumero, ATitular: string; ASaldo, ATasaPorMil: Integer);
begin
  inherited Create(ANumero, ATitular, ASaldo);
  FTasaPorMil := ATasaPorMil;
end;

procedure TCuentaAhorros.CerrarMes;
begin
  if FSaldo > 0 then
    FSaldo := FSaldo + FSaldo * FTasaPorMil div 1000;
  inherited CerrarMes;
end;

function TCuentaAhorros.Tipo: string;
begin
  Result := 'Ahorros';
end;

constructor TCuentaCorriente.Create(const ANumero, ATitular: string; ASaldo, ACupo, ACuota: Integer);
begin
  inherited Create(ANumero, ATitular, ASaldo);
  FCupo := ACupo;
  FCuota := ACuota;
end;

function TCuentaCorriente.Retirar(Valor: Integer): Boolean;
begin
  Result := inherited Retirar(Valor);
  if not Result then
    WriteLn('  Rechazado: ', FNumero, ' supera el cupo en ', Valor - Disponible);
end;

function TCuentaCorriente.Disponible: Integer;
begin
  Result := FSaldo + FCupo;
end;

procedure TCuentaCorriente.CerrarMes;
begin
  FSaldo := FSaldo - FCuota - FMovimientos * 300;
  inherited CerrarMes;
end;

function TCuentaCorriente.Tipo: string;
begin
  Result := 'Corriente';
end;

var
  Lista: array[1..3] of TCuenta;
  Total: Integer;
  I: Integer;

procedure Retiro(C: TCuenta; Valor: Integer);
begin
  if C.Retirar(Valor) then
  begin
    WriteLn('  Retiro de ', Valor, ' en ', C.Numero, ' aprobado');
    if Exento(Valor, 100000) then
      WriteLn('  Exento de GMF')
    else
      WriteLn('  GMF: ', Gmf(Valor));
  end
  else
    WriteLn('  Retiro de ', Valor, ' en ', C.Numero, ' negado');
end;

procedure Listar;
var
  J: Integer;
begin
  for J := 1 to 3 do
    WriteLn(Lista[J].Resumen, ', ', Estado(Lista[J].Saldo));
end;

begin
  Lista[1] := TCuentaAhorros.Create('AH-001', 'Ana Ruiz', 1500000, 8);
  Lista[2] := TCuentaCorriente.Create('CC-002', 'Luis Pardo', 200000, 500000, 12000);
  Lista[3] := TCuenta.Create('BA-003', 'Marta Gil', 50000);
  Encabezado('Apertura');
  Listar;
  Encabezado('Movimientos');
  Lista[1].Consignar(250000);
  Retiro(Lista[1], 2000000);
  Retiro(Lista[2], 650000);
  Retiro(Lista[2], 100000);
  Lista[2].Consignar(30000);
  Retiro(Lista[3], 50000);
  Encabezado('Cierre de mes');
  Total := 0;
  for I := 1 to 3 do
  begin
    Lista[I].CerrarMes;
    Total := Total + Lista[I].Saldo;
  end;
  Listar;
  WriteLn('Saldo total del banco: ', Total);
  for I := 1 to 3 do
    Lista[I].Free;
end.
