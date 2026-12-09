unit Cuentas;

interface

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

implementation

uses SysUtils, Informes;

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
  Result := TituloCuenta(Tipo, FNumero, FTitular) + ': saldo ' + IntToStr(FSaldo) +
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

end.
