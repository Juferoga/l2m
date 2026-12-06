program Polimorfismo;

uses
  SysUtils;

type
  TFigura = class
  private
    FNombre: string;
  protected
    FEscala: Integer;
  public
    constructor Create(const ANombre: string);
    destructor Destroy; override;
    function Area: Double; virtual;
    function Perimetro: Double; virtual;
    function Describir: string; virtual;
    procedure Escalar(Factor: Integer); virtual;
    function Linea: string;
    property Nombre: string read FNombre;
    property Escala: Integer read FEscala;
  end;

  TRectangulo = class(TFigura)
  private
    FAncho: Double;
    FAlto: Double;
  public
    constructor Create(AAncho, AAlto: Double);
    function Area: Double; override;
    function Perimetro: Double; override;
    procedure Escalar(Factor: Integer); override;
  end;

  TCuadrado = class(TRectangulo)
  public
    constructor Create(ALado: Double);
    function Describir: string; override;
  end;

  TCirculo = class(TFigura)
  private
    FRadio: Integer;
  public
    constructor Create(ARadio: Integer);
    function Area: Double; override;
    function Perimetro: Double; override;
    function Describir: string; override;
    procedure Escalar(Factor: Integer); override;
  end;

  TOperacion = class
  public
    function Aplicar(A, B: Integer): Integer; virtual; abstract;
    function Nombre: string; virtual; abstract;
    function Informe(A, B: Integer): string;
  end;

  TSuma = class(TOperacion)
  public
    function Aplicar(A, B: Integer): Integer; override;
    function Nombre: string; override;
  end;

  TResta = class(TOperacion)
  public
    function Aplicar(A, B: Integer): Integer; override;
    function Nombre: string; override;
  end;

const
  Pi3 = 3.14;

constructor TFigura.Create(const ANombre: string);
begin
  inherited Create;
  FNombre := ANombre;
  FEscala := 1;
end;

destructor TFigura.Destroy;
begin
  WriteLn('Destruyendo ', FNombre);
  inherited;
end;

function TFigura.Area: Double;
begin
  Result := 0;
end;

function TFigura.Perimetro: Double;
begin
  Result := 0;
end;

function TFigura.Describir: string;
begin
  Result := FNombre + ' area=' + FormatFloat('0.00', Area) + ' perimetro=' + FormatFloat('0.00', Perimetro);
end;

procedure TFigura.Escalar(Factor: Integer);
begin
  FEscala := FEscala * Factor;
end;

function TFigura.Linea: string;
begin
  Result := '* ' + Describir + ' (x' + IntToStr(FEscala) + ')';
end;

constructor TRectangulo.Create(AAncho, AAlto: Double);
begin
  inherited Create('Rectangulo');
  FAncho := AAncho;
  FAlto := AAlto;
end;

function TRectangulo.Area: Double;
begin
  Result := FAncho * FAlto;
end;

function TRectangulo.Perimetro: Double;
begin
  Result := 2 * (FAncho + FAlto);
end;

procedure TRectangulo.Escalar(Factor: Integer);
begin
  inherited Escalar(Factor);
  FAncho := FAncho * Factor;
  FAlto := FAlto * Factor;
end;

constructor TCuadrado.Create(ALado: Double);
begin
  inherited Create(ALado, ALado);
  FNombre := 'Cuadrado';
end;

function TCuadrado.Describir: string;
begin
  Result := 'Cuadrado especial: ' + inherited Describir;
end;

constructor TCirculo.Create(ARadio: Integer);
begin
  inherited Create('Circulo');
  FRadio := ARadio;
end;

function TCirculo.Area: Double;
begin
  Result := Pi3 * FRadio * FRadio;
end;

function TCirculo.Perimetro: Double;
begin
  Result := 2 * Pi3 * FRadio;
end;

function TCirculo.Describir: string;
begin
  Result := 'Circulo r=' + IntToStr(FRadio) + ' ' + inherited Describir;
end;

procedure TCirculo.Escalar(Factor: Integer);
begin
  inherited;
  FRadio := FRadio * Factor;
end;

function TOperacion.Informe(A, B: Integer): string;
begin
  Result := Nombre + '(' + IntToStr(A) + ', ' + IntToStr(B) + ') = ' + IntToStr(Aplicar(A, B));
end;

function TSuma.Aplicar(A, B: Integer): Integer;
begin
  Result := A + B;
end;

function TSuma.Nombre: string;
begin
  Result := 'suma';
end;

function TResta.Aplicar(A, B: Integer): Integer;
begin
  Result := A - B;
end;

function TResta.Nombre: string;
begin
  Result := 'resta';
end;

procedure Mostrar(F: TFigura);
begin
  WriteLn(F.Linea);
end;

var
  Figuras: array[1..4] of TFigura;
  Operaciones: array[1..2] of TOperacion;
  Total: Double;
  I: Integer;

begin
  Figuras[1] := TRectangulo.Create(3, 4.5);
  Figuras[2] := TCuadrado.Create(2);
  Figuras[3] := TCirculo.Create(5);
  Figuras[4] := TFigura.Create('Generica');
  Total := 0;
  for I := 1 to 3 do
  begin
    Mostrar(Figuras[I]);
    Total := Total + Figuras[I].Area;
  end;
  WriteLn('Area total: ', FormatFloat('0.00', Total));
  for I := 1 to 3 do
    Figuras[I].Escalar(2);
  WriteLn('Despues de escalar');
  for I := 1 to 4 do
    WriteLn(Figuras[I].Describir);
  WriteLn('Escala del circulo: ', Figuras[3].Escala);
  for I := 1 to 4 do
    Figuras[I].Free;
  Operaciones[1] := TSuma.Create;
  Operaciones[2] := TResta.Create;
  for I := 1 to 2 do
    WriteLn(Operaciones[I].Informe(10, 4));
  Operaciones[1].Free;
  Operaciones[2].Free;
end.
