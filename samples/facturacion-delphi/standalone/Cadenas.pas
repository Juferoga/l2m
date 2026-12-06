program Cadenas;

uses
  SysUtils;

var
  Nombre, Codigo: string;
  Largo: Integer;
  Activo: Boolean;

begin
  Nombre := 'cliente ficticio';
  Codigo := UpperCase(Copy(Nombre, 1, 3)) + '-' + IntToStr(2026);
  Largo := Length(Nombre);
  Activo := Largo > 10;
  WriteLn('Nombre: ', UpperCase(Nombre));
  WriteLn('Codigo: ', Codigo);
  WriteLn('Largo: ', Largo);
  WriteLn('Posicion: ', Pos('fict', Nombre));
  WriteLn('Recortado: [', Trim('  espacio  '), ']');
  WriteLn('Activo: ', Activo);
  WriteLn(Format('%s tiene %d letras', [Nombre, Largo]));
  WriteLn('Monto: ', FormatFloat('0.00', 1234.5));
end.
