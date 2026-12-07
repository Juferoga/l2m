program Ciclos;

var
  I, Suma, N: Integer;
  Saldo: Currency;

begin
  Suma := 0;
  for I := 1 to 10 do
    Suma := Suma + I;
  WriteLn('Suma 1..10: ', Suma);
  for I := 3 downto 1 do
    WriteLn('Cuenta regresiva ', I);
  Saldo := 1000;
  N := 0;
  while Saldo < 1500 do
  begin
    Saldo := Saldo * 1.1;
    Inc(N);
  end;
  WriteLn('Meses: ', N, ' saldo ', Saldo:0:2);
  repeat
    Dec(N);
  until N <= 0;
  WriteLn('N final: ', N);
end.
