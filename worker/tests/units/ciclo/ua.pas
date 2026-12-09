unit UA;
interface
uses UB;
type
  TContador = class
  public
    N: Integer;
  end;
procedure PingA(N: Integer);
implementation
procedure PingA(N: Integer);
begin
  if N > 0 then
  begin
    WriteLn('ping ', N);
    PongB(N - 1);
  end;
end;
end.
