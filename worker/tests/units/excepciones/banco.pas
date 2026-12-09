program Banco;
uses SysUtils, Errores;
begin
  try
    Fallar(-1);
  except
    on E: ESaldo do WriteLn('saldo ', E.Message);
    on E: Exception do WriteLn('general ', E.Message);
  end;
  try
    Fallar(1);
  except
    on E: ESaldo do WriteLn('saldo ', E.Message);
    on E: Exception do WriteLn('general ', E.Message);
  end;
end.
