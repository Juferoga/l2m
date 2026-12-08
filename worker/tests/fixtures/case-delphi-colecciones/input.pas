{$mode objfpc}{$H+}
program Colecciones;

uses
  SysUtils, Classes, Generics.Collections;

type
  TItem = class
  public
    N: Integer;
    constructor Create(AN: Integer);
    destructor Destroy; override;
  end;

  TEnteros = specialize TList<Integer>;
  TItems = specialize TObjectList<TItem>;
  TTabla = specialize TDictionary<string, Integer>;

constructor TItem.Create(AN: Integer);
begin
  N := AN;
end;

destructor TItem.Destroy;
begin
  WriteLn('free ', N);
  inherited Destroy;
end;

function Suma(Lista: TEnteros): Integer;
var
  V: Integer;
begin
  Result := 0;
  for V in Lista do
    Result := Result + V;
end;

procedure Volcar(Tabla: TTabla);
var
  P: specialize TPair<string, Integer>;
  Orden: TStringList;
begin
  Orden := TStringList.Create;
  for P in Tabla do
    Orden.Add(P.Key + '=' + IntToStr(P.Value));
  Orden.Sort;
  WriteLn(Tabla.Count, ' ', Orden.CommaText);
  Orden.Free;
end;

var
  LI: TEnteros;
  LS: specialize TList<string>;
  LF: specialize TList<Double>;
  O: TItems;
  D: TTabla;
  Grupos: specialize TDictionary<Integer, TEnteros>;
  L64: specialize TList<Int64>;
  DD: specialize TDictionary<string, Double>;
  DK: specialize TDictionary<Int64, string>;
  Fila: array[1..3] of TEnteros;
  Hojas: array of TTabla;
  It: TItem;
  I, V: Integer;
  S, T: string;
begin
  LI := TEnteros.Create;
  LI.Add(5);
  LI.Add(3);
  WriteLn(LI.Add(9));
  LI.Insert(0, 7);
  LI.Insert(4, 1);
  S := '';
  for I in LI do
    S := S + IntToStr(I) + ' ';
  WriteLn(S);
  LI.Sort;
  S := '';
  for I in LI do
    S := S + IntToStr(I) + ' ';
  WriteLn(S, LI.Count, ' ', Suma(LI));
  WriteLn(LI.IndexOf(9), ' ', LI.IndexOf(4), ' ', LI.Contains(3), ' ', LI.Remove(5), ' ', LI.Remove(42));
  LI.Exchange(0, 1);
  LI.Delete(0);
  LI[0] := 11;
  LI.Items[1] := LI.Items[1] + 100;
  WriteLn(LI[0], ' ', LI.Items[1], ' ', LI.Count);
  LI.Clear;
  WriteLn(LI.Count);
  LI.Free;
  LS := specialize TList<string>.Create;
  LS.Add('b');
  LS.Add('B');
  LS.Add('a');
  LS.Add('_');
  LS.Sort;
  S := '';
  for T in LS do
    S := S + T + ' ';
  WriteLn(S, LS.IndexOf('A'), ' ', LS.IndexOf('a'));
  LS.Free;
  LF := specialize TList<Double>.Create;
  LF.Add(2.5);
  LF.Add(-1.25);
  LF.Sort;
  WriteLn(LF[0]:0:2, ' ', LF[1]:0:2);
  LF.Free;
  O := TItems.Create;
  O.Add(TItem.Create(1));
  O.Add(TItem.Create(2));
  O.Add(TItem.Create(3));
  O.Add(TItem.Create(4));
  WriteLn('delete');
  O.Delete(0);
  WriteLn('remove');
  It := O[0];
  O.Remove(It);
  WriteLn('set');
  O[0] := TItem.Create(5);
  WriteLn('exchange');
  O.Exchange(0, 1);
  WriteLn(O[0].N, O.Items[1].N, O.Count, O.OwnsObjects);
  WriteLn('clear');
  O.Clear;
  O.Add(TItem.Create(6));
  O.Add(TItem.Create(7));
  S := '';
  for It in O do
    S := S + IntToStr(It.N) + ' ';
  WriteLn(S);
  WriteLn('free');
  O.Free;
  O := TItems.Create(False);
  It := TItem.Create(8);
  O.Add(It);
  O.Delete(0);
  O.Free;
  WriteLn('noowns ', It.N);
  It.Free;
  O := TItems.Create;
  O.OwnsObjects := False;
  O.Add(TItem.Create(9));
  O.Clear;
  O.OwnsObjects := True;
  O.Add(TItem.Create(10));
  O.Free;
  D := TTabla.Create;
  D.Add('uno', 1);
  D.Add('dos', 2);
  D.AddOrSetValue('uno', 11);
  D.AddOrSetValue('tres', 3);
  WriteLn(D.Count, ' ', D['uno'], ' ', D.Items['dos'], ' ', D.ContainsKey('dos'), D.ContainsKey('DOS'));
  D['dos'] := 22;
  D.Items['uno'] := 12;
  WriteLn(D['dos']);
  V := 99;
  if D.TryGetValue('zz', V) then
    WriteLn('zz ', V)
  else
    WriteLn('sin zz ', V);
  if D.TryGetValue('tres', V) then
    WriteLn('tres ', V);
  Volcar(D);
  D.Remove('tres');
  D.Remove('nada');
  Volcar(D);
  D.Clear;
  WriteLn(D.Count);
  D.Free;
  L64 := specialize TList<Int64>.Create;
  I := 7;
  L64.Add(I);
  L64.Add(1);
  L64.Add(2);
  L64[0] := I + 1;
  L64.Items[2] := 3;
  WriteLn(L64[0], ' ', L64.IndexOf(1), ' ', L64.Contains(3), ' ', L64.Remove(1), ' ', L64.Count);
  L64.Free;
  LF := specialize TList<Double>.Create;
  LF.Add(I);
  LF.Add(1);
  LF.Insert(0, 2);
  LF[1] := I + 1;
  WriteLn(LF[0]:0:1, ' ', LF[1]:0:1, ' ', LF.IndexOf(1), ' ', LF.Contains(2));
  LF.Free;
  DD := specialize TDictionary<string, Double>.Create;
  DD.Add('a', 0);
  DD['a'] := I;
  DD.AddOrSetValue('b', 2);
  WriteLn(DD['a']:0:1, ' ', DD.Items['b']:0:1, ' ', DD.Count);
  DD.Free;
  DK := specialize TDictionary<Int64, string>.Create;
  DK.Add(1, 'uno');
  DK.AddOrSetValue(I, 'siete');
  DK.Items[1] := 'UNO';
  WriteLn(DK[1], ' ', DK.ContainsKey(I), ' ', DK.ContainsKey(2), ' ', DK.Count);
  DK.Remove(1);
  WriteLn(DK.Count);
  DK.Free;
  for I := 1 to 3 do
  begin
    Fila[I] := TEnteros.Create;
    Fila[I].Add(I * 10);
  end;
  WriteLn(Fila[1][0] + Fila[2][0] + Fila[3][0]);
  for I := 1 to 3 do
    Fila[I].Free;
  SetLength(Hojas, 2);
  Hojas[0] := TTabla.Create;
  Hojas[1] := TTabla.Create;
  Hojas[0].Add('x', 1);
  Hojas[1].Add('y', 2);
  Hojas[1].Items['y'] := 5;
  WriteLn(Hojas[0]['x'] + Hojas[1]['y'], ' ', Length(Hojas));
  Hojas[0].Free;
  Hojas[1].Free;
  It := TItem.Create(50);
  WriteLn(It.ClassName);
  It.Free;
  Grupos := specialize TDictionary<Integer, TEnteros>.Create;
  for I := 1 to 6 do
  begin
    if not Grupos.ContainsKey(I mod 2) then
      Grupos.Add(I mod 2, TEnteros.Create);
    Grupos[I mod 2].Add(I);
  end;
  WriteLn(Suma(Grupos[0]), ' ', Suma(Grupos[1]), ' ', Grupos[1].Count);
  Grupos[0].Free;
  Grupos[1].Free;
  Grupos.Free;
end.
