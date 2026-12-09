unit UM;
interface
type
  TM = class
  public
    Valor: Integer;
  end;
var
  VM: TM;
implementation
initialization
  WriteLn('init UM');
  VM := TM.Create;
end.
