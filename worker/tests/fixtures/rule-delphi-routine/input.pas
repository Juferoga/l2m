function Square(X: Integer): Integer;
begin
  Result := X * X;
end;

procedure Show(Value: Integer);
begin
  WriteLn(IntToStr(Value));
end;
