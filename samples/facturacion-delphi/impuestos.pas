unit Impuestos;

interface

const
  TasaIva = 0.19;

function CalcularIva(Base: Currency): Currency;
function TotalConIva(Base: Currency): Currency;

implementation

function CalcularIva(Base: Currency): Currency;
begin
  Result := Base * TasaIva;
end;

function TotalConIva(Base: Currency): Currency;
begin
  Result := Base + CalcularIva(Base);
end;

end.
