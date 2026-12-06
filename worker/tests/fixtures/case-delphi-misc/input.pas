program Misc;
var
  S, T: string;
  N, K: Integer;
  X: Double;
  Ok: Boolean;
  C: Char;

procedure Swap(var A, B: Integer);
var
  Tmp: Integer;
begin
  Tmp := A;
  A := B;
  B := Tmp;
end;

function Fact(N: Integer): Int64;
begin
  if N <= 1 then
    Result := 1
  else
    Result := N * Fact(N - 1);
end;

function Sign(V: Integer): Integer;
begin
  Result := 0;
  if V > 0 then
    Exit(1);
  if V < 0 then
  begin
    Result := -1;
    Exit;
  end;
end;

begin
  S := 'Hola';
  T := UpperCase(S) + ' ' + Copy(S, 2, 3);
  N := Length(T);
  K := Pos('LA', T);
  X := N / 4;
  Ok := (N mod 2 = 0) and not (K = 0);
  C := S[1];
  WriteLn(S, ' ', N, ' ', X:0:3, ' ', Ok);
  if C in ['A'..'Z', 'h'] then
    WriteLn('Mayuscula');
  for N := 10 downto 1 do
  begin
    if N = 5 then
      Continue;
    if N = 2 then
      Break;
    Write(N);
  end;
  K := StrToInt('42') div 5;
  WriteLn(IntToStr(Fact(5)) + ' ' + FloatToStr(Sqrt(16.0)));
  WriteLn(Format('%d de %s: %.2f', [K, S, X]));
  Swap(N, K);
  case Sign(-3) of
    -1: WriteLn('neg');
    0: WriteLn('cero');
    1: WriteLn('pos');
  end;
  try
    K := K div N;
  except
    on E: Exception do
      WriteLn('Error');
  end;
  try
    WriteLn('cuerpo');
  finally
    WriteLn('fin');
  end;
  goto Fin;
  Halt(1);
end.
