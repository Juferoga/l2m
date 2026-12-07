program Punteros;

type
  PNode = ^TNode;
  TNode = record
    Value: Integer;
    Next: PNode;
  end;
  TCounter = class
    Count: Integer;
    procedure Increment;
  end;

var
  Head: PNode;
  Counter: TCounter;
  Total: Integer;

procedure TCounter.Increment;
begin
  Inc(Count);
end;

begin
  Total := 0;
  New(Head);
  Head^.Value := 42;
  with Head^ do
    Value := Value + 1;
  Counter := TCounter.Create;
  Counter.Increment;
  Total := Total + 1;
  asm
    nop
  end;
  WriteLn('Total: ', Total);
  Dispose(Head);
end.
