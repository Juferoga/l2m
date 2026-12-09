unit Errores;
interface
uses SysUtils;
type
  ESaldo = class(Exception)
  end;
procedure Fallar(N: Integer);
implementation
procedure Fallar(N: Integer);
begin
  if N < 0 then
    raise ESaldo.Create('negativo')
  else
    raise Exception.Create('otro');
end;
end.
