unit Utilidades;

interface

type
  TColor = (Rojo, Verde, Azul);

function Clamp(Value, Low, High: Integer): Integer;
procedure Show(Color: TColor);

implementation

uses SysUtils;

var
  Calls: Integer = 0;

function Clamp(Value, Low, High: Integer): Integer;
begin
  Inc(Calls);
  if Value < Low then
    Result := Low
  else if Value > High then
    Result := High
  else
    Result := Value;
end;

procedure Show(Color: TColor);
begin
  case Color of
    Rojo: WriteLn('rojo');
    Verde: WriteLn('verde');
  else
    WriteLn('otro');
  end;
end;

function Helper: Integer;
begin
  Result := Calls * 2;
end;

initialization
  Calls := 0;
end.
