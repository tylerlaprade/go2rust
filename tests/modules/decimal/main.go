package main

import (
	"encoding/json"
	"fmt"

	"github.com/shopspring/decimal"
)

type bill struct {
	Total decimal.Decimal     `json:"total"`
	Tip   *decimal.Decimal    `json:"tip"`
	Maybe decimal.NullDecimal `json:"maybe"`
	List  []decimal.Decimal   `json:"list"`
	By    map[string]int      `json:"by"`
}

func main() {
	a, b := decimal.RequireFromString("136.02"), decimal.RequireFromString("-0.0000000003")
	fmt.Println(a.Add(b), a.Sub(b), a.Mul(b), a.Div(decimal.NewFromInt(3)), a.Mod(decimal.NewFromInt(7)), a.Neg(), b.Abs())
	fmt.Println(a.Cmp(b), a.Equal(decimal.New(13602, -2)), b.IsNegative(), decimal.Zero.IsZero(), a.Exponent(), a.Coefficient())
	for _, s := range []string{"2.5", "-2.5", "3.5", "1.005", "123456.789"} {
		d := decimal.RequireFromString(s)
		fmt.Println(s, d.Round(0), d.RoundBank(0), d.RoundUp(2), d.RoundDown(2), d.RoundCeil(1), d.RoundFloor(1), d.Truncate(1), d.StringFixed(4), d.StringFixedCash(5), d.Floor(), d.Ceil())
	}
	q, r := a.QuoRem(decimal.NewFromInt(7), 3)
	fmt.Println(q, r)
	fmt.Println(decimal.NewFromFloat(0.1).Add(decimal.NewFromFloat(0.2)), decimal.NewFromFloat32(0.1), decimal.NewFromFloatWithExponent(1.23456, -3))
	p, err := decimal.NewFromInt(2).PowWithPrecision(decimal.RequireFromString("0.5"), 30)
	fmt.Println(p, err, decimal.NewFromInt(2).Pow(decimal.NewFromInt(-3)))
	ln, err := decimal.NewFromInt(10).Ln(25)
	e, err2 := decimal.NewFromInt(1).ExpTaylor(25)
	fmt.Println(ln, err, e, err2, decimal.NewFromInt(1).Sin(), decimal.NewFromInt(1).Atan())
	fmt.Println(decimal.Sum(a, b, a), decimal.Avg(a, a, b), decimal.Max(a, b), decimal.Min(a, b))
	for _, s := range []string{"1e5", "1E-5", ".5", "", "1.2.3", "abc", "$1", "99999999999999999999999999.99999999999999999999"} {
		d, err := decimal.NewFromString(s)
		fmt.Println(d, err)
	}
	j, err := json.Marshal(bill{Total: a, List: []decimal.Decimal{b}, By: map[string]int{"b": 1, "a": 2}})
	fmt.Println(string(j), err)
	var back bill
	fmt.Println(json.Unmarshal([]byte(`{"total": 12.50, "tip": "0.1", "maybe": "7"}`), &back), back.Total, back.Tip, back.Maybe.Valid)
	fmt.Println(json.Unmarshal([]byte(`{"total": "x"}`), &back))
	f, exact := decimal.RequireFromString("0.1").Float64()
	fmt.Println(f, exact, a.IntPart(), a.BigInt(), a.Rat(), a.InexactFloat64(), a.NumDigits())
	bin, _ := a.MarshalBinary()
	var again decimal.Decimal
	fmt.Println(again.UnmarshalBinary(bin), again, fmt.Sprintf("%v %s", again, again))
	defer func() { fmt.Println("recovered", recover()) }()
	a.Div(decimal.Zero)
}
