unit Cuotas;

interface

function MonthlyPayment(Principal: Currency; Months: Integer): Currency;
function IsEligible(Score: Integer): Boolean;

implementation

const
  BaseFee = 15000;

function MonthlyPayment(Principal: Currency; Months: Integer): Currency;
begin
  if Months <= 0 then
    Exit(0);
  Result := Principal / Months + BaseFee;
end;

function IsEligible(Score: Integer): Boolean;
begin
  Result := (Score >= 650) and (Score <= 850);
end;

end.
