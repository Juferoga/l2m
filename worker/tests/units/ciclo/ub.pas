unit UB;
interface
procedure PongB(N: Integer);
implementation
uses UA;
procedure PongB(N: Integer);
var C: TContador;
begin
  C := TContador.Create;
  C.N := N;
  if C.N > 0 then
  begin
    WriteLn('pong ', C.N);
    PingA(C.N - 1);
  end;
  C.Free;
end;
end.
