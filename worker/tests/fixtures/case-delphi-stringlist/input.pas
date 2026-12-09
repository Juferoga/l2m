{$mode delphi}{$H+}
program Cadenas;

uses
  SysUtils, Classes;

procedure Mostrar(const Titulo: string; Lista: TStrings);
var
  I: Integer;
  S: string;
begin
  S := Titulo + ' ' + IntToStr(Lista.Count) + ':';
  for I := 0 to Lista.Count - 1 do
    S := S + ' [' + Lista[I] + ']';
  WriteLn(S);
end;

procedure Ver(Sender: TObject);
begin
  WriteLn('sender ', Assigned(Sender));
end;

function Unir(Lista: TStringList): string;
var
  S: string;
begin
  Result := '';
  for S in Lista do
    Result := Result + S + ';';
end;

var
  L, M: TStringList;
  S: string;
  I, N: Integer;
  Ob, Otro: TObject;
begin
  L := TStringList.Create;
  try
    L.Add('b');
    L.Add('A');
    L.Add('a b');
    L.Add('');
    L.Add('x"y');
    L.Add('c,d');
    L.Add(' lead');
    WriteLn(L.CommaText);
    L.Delimiter := ';';
    WriteLn(L.DelimitedText);
    WriteLn(L.IndexOf('a'), ' ', L.IndexOf('B'), ' ', L.IndexOf('zz'));
    L.Sort;
    WriteLn(L.CommaText);
    L.Clear;
    L.CommaText := 'uno, dos "tres cuatro",cinco,,"a""b" , seis';
    Mostrar('comma', L);
    L.Text := 'l1'#13#10'l2'#10'l3'#13'l4'#10;
    Mostrar('text', L);
    L.Text := 'x'#10#10;
    WriteLn(L.Count);
    L.Clear;
    L.Add('k=v');
    L.AddPair('Nom', 'Val');
    L.Add('sinigual');
    L.Add('k2=v=2');
    WriteLn(L.Names[0], '|', L.Names[1], '|', L.Names[2], '|', L.Names[3]);
    WriteLn(L.Values['K'], '|', L.Values['nom'], '|', L.Values['zz'], '|', L.Values['k2']);
    WriteLn(L.ValueFromIndex[0], '|', L.ValueFromIndex[2], '|', L.ValueFromIndex[3]);
    L.Values['k'] := 'nuevo';
    L.Values['otro'] := 'o';
    WriteLn(L.CommaText);
    L.ValueFromIndex[0] := 'vfi';
    WriteLn(L.CommaText);
    L.Clear;
    L.Sorted := True;
    L.Duplicates := dupIgnore;
    L.Add('m');
    L.Add('B');
    L.Add('a');
    WriteLn(L.Add('b'), ' ', L.Add('M'));
    WriteLn(L.CommaText);
    L.Duplicates := dupAccept;
    L.Add('c');
    WriteLn(L.CommaText, ' ', L.Sorted);
    L.Sorted := False;
    L.Insert(0, 'zz');
    L.Exchange(0, 1);
    WriteLn(L.CommaText);
    L.Sorted := True;
    WriteLn(L.CommaText, ' ', L.IndexOf('ZZ'));
    WriteLn(Unir(L));
    L.Clear;
    L.Sorted := True;
    L.Duplicates := dupAccept;
    L.Add('b');
    L.Add('a');
    L.Add('B');
    L.Add('A');
    L.Add('a');
    WriteLn(L.CommaText);
    L.Sorted := False;
    L.Clear;
    L.Add('x');
    L.Add('y');
    L.Delete(0);
    WriteLn(L[0], L.Strings[0], L.Count);
    L.Strings[0] := 'w';
    L[0] := L[0] + '!';
    WriteLn('[', L.Text, ']');
    L.Clear;
    L.Add('');
    WriteLn('[', L.CommaText, ']');
    L.Clear;
    WriteLn('[', L.CommaText, '][', L.Text, ']');
    L.CommaText := 'a,';
    WriteLn(L.Count);
    L.Delimiter := '|';
    L.DelimitedText := 'p|q r|"s|t"';
    WriteLn(L.Count, ' ', L[2], ' ', L.Delimiter);
    M := TStringList.Create;
    M.Text := L.Text;
    M.Add('extra');
    WriteLn(M.Count, ' ', L.Count, ' ', M.ClassName);
    N := 0;
    for I := 0 to M.Count - 1 do
      if Pos('e', M[I]) > 0 then
        N := N + 1;
    WriteLn(N);
    FreeAndNil(M);
    WriteLn(Assigned(M));
    Ob := TObject.Create;
    Otro := TObject.Create;
    WriteLn(Ob = Otro, ' ', Ob = Ob, ' ', Ob <> nil);
    FreeAndNil(Otro);
    WriteLn(Assigned(Otro));
    Ob.Free;
    Ver(L);
    Ob := L;
    WriteLn(Assigned(Ob));
    L.BeginUpdate;
    L.Add('u');
    L.EndUpdate;
    if L.Duplicates = dupAccept then
      WriteLn('acepta')
    else
      WriteLn('no acepta');
    Assert(L.Count = 5, 'cuenta');
    S := L[0];
    WriteLn(S);
  finally
    L.Free;
  end;
end.
