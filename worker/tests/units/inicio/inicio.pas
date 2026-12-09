program Inicio;
uses UM, UA, UZ;
var
  A: TA;
  Z: TZ;
begin
  A := TA.Create;
  Z := TZ.Create;
  A.Valor := 1;
  Z.Valor := 2;
  VM.Valor := 3;
  WriteLn('main ', A.Valor + Z.Valor + VM.Valor);
  A.Free;
  Z.Free;
end.
