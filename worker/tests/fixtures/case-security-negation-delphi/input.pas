program Neg;
var
  a, b: Integer;
  x, y: Double;
begin
  b := 10;
  y := 3.0;
  a := -(-b);
  x := -(-y);
  a := a - (-b);
  WriteLn(a, ' ', b);
  if x = y then
    WriteLn('X OK');
end.
