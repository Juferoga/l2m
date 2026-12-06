package cuotas

import "math/big"

const BASE_FEE = 15000

func MonthlyPayment(principal int64, months int) int64 {
	var result int64
	if months <= 0 {
		return 0
	}
	result = narrow(roundDiv(decAdd(decQuo(big.NewInt(principal), big.NewInt(int64(months)), 38), decMul(big.NewInt(15000), pow10(42))), pow10(38)))
	return result
}

func IsEligible(score int) bool {
	return score >= 650 && score <= 850
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
}

func decMul(left, right *big.Int) *big.Int {
	return new(big.Int).Mul(left, right)
}

func decDiv(left, right *big.Int) *big.Int {
	if right.Sign() == 0 {
		panic("división decimal por cero")
	}
	return new(big.Int).Quo(left, right)
}

func decQuo(left, right *big.Int, shift int64) *big.Int {
	return decDiv(new(big.Int).Mul(left, pow10(shift)), right)
}

func roundDiv(value, divisor *big.Int) *big.Int {
	half := new(big.Int).Quo(divisor, big.NewInt(2))
	if value.Sign() < 0 {
		half.Neg(half)
	}
	return decDiv(new(big.Int).Add(value, half), divisor)
}

func pow10(exponent int64) *big.Int {
	return new(big.Int).Exp(big.NewInt(10), big.NewInt(exponent), nil)
}

func narrow(value *big.Int) int64 {
	if !value.IsInt64() {
		panic("desbordamiento decimal: el valor no cabe en int64")
	}
	return value.Int64()
}
