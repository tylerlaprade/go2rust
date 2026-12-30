package main

import (
	"errors"
	"fmt"
	"strconv"
)

func signed7() {
	for _, s := range []string{"-65", "-64", "-63", "62", "63", "64", "+63", "63x", "-63-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned7() {
	for _, s := range []string{"-1", "0", "1", "126", "127", "128", "+127", "127x", "-127-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed8() {
	for _, s := range []string{"-129", "-128", "-127", "126", "127", "128", "+127", "127x", "-127-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned8() {
	for _, s := range []string{"-1", "0", "1", "254", "255", "256", "+255", "255x", "-255-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed9() {
	for _, s := range []string{"-257", "-256", "-255", "254", "255", "256", "+255", "255x", "-255-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned9() {
	for _, s := range []string{"-1", "0", "1", "510", "511", "512", "+511", "511x", "-511-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed15() {
	for _, s := range []string{"-16385", "-16384", "-16383", "16382", "16383", "16384", "+16383", "16383x", "-16383-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned15() {
	for _, s := range []string{"-1", "0", "1", "32766", "32767", "32768", "+32767", "32767x", "-32767-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed16() {
	for _, s := range []string{"-32769", "-32768", "-32767", "32766", "32767", "32768", "+32767", "32767x", "-32767-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned16() {
	for _, s := range []string{"-1", "0", "1", "65534", "65535", "65536", "+65535", "65535x", "-65535-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed17() {
	for _, s := range []string{"-65537", "-65536", "-65535", "65534", "65535", "65536", "+65535", "65535x", "-65535-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned17() {
	for _, s := range []string{"-1", "0", "1", "131070", "131071", "131072", "+131071", "131071x", "-131071-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed31() {
	for _, s := range []string{"-1073741825", "-1073741824", "-1073741823", "1073741822", "1073741823", "1073741824", "+1073741823", "1073741823x", "-1073741823-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned31() {
	for _, s := range []string{"-1", "0", "1", "2147483646", "2147483647", "2147483648", "+2147483647", "2147483647x", "-2147483647-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed32() {
	for _, s := range []string{"-2147483649", "-2147483648", "-2147483647", "2147483646", "2147483647", "2147483648", "+2147483647", "2147483647x", "-2147483647-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned32() {
	for _, s := range []string{"-1", "0", "1", "4294967294", "4294967295", "4294967296", "+4294967295", "4294967295x", "-4294967295-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed33() {
	for _, s := range []string{"-4294967297", "-4294967296", "-4294967295", "4294967294", "4294967295", "4294967296", "+4294967295", "4294967295x", "-4294967295-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned33() {
	for _, s := range []string{"-1", "0", "1", "8589934590", "8589934591", "8589934592", "+8589934591", "8589934591x", "-8589934591-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed52() {
	for _, s := range []string{"-2251799813685249", "-2251799813685248", "-2251799813685247", "2251799813685246", "2251799813685247", "2251799813685248", "+2251799813685247", "2251799813685247x", "-2251799813685247-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned52() {
	for _, s := range []string{"-1", "0", "1", "4503599627370494", "4503599627370495", "4503599627370496", "+4503599627370495", "4503599627370495x", "-4503599627370495-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed53() {
	for _, s := range []string{"-4503599627370497", "-4503599627370496", "-4503599627370495", "4503599627370494", "4503599627370495", "4503599627370496", "+4503599627370495", "4503599627370495x", "-4503599627370495-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned53() {
	for _, s := range []string{"-1", "0", "1", "9007199254740990", "9007199254740991", "9007199254740992", "+9007199254740991", "9007199254740991x", "-9007199254740991-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed54() {
	for _, s := range []string{"-9007199254740993", "-9007199254740992", "-9007199254740991", "9007199254740990", "9007199254740991", "9007199254740992", "+9007199254740991", "9007199254740991x", "-9007199254740991-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned54() {
	for _, s := range []string{"-1", "0", "1", "18014398509481982", "18014398509481983", "18014398509481984", "+18014398509481983", "18014398509481983x", "-18014398509481983-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed63() {
	for _, s := range []string{"-4611686018427387905", "-4611686018427387904", "-4611686018427387903", "4611686018427387902", "4611686018427387903", "4611686018427387904", "+4611686018427387903", "4611686018427387903x", "-4611686018427387903-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned63() {
	for _, s := range []string{"-1", "0", "1", "9223372036854775806", "9223372036854775807", "9223372036854775808", "+9223372036854775807", "9223372036854775807x", "-9223372036854775807-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed64() {
	for _, s := range []string{"-9223372036854775809", "-9223372036854775808", "-9223372036854775807", "9223372036854775806", "9223372036854775807", "9223372036854775808", "+9223372036854775807", "9223372036854775807x", "-9223372036854775807-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned64() {
	for _, s := range []string{"-1", "0", "1", "18446744073709551614", "18446744073709551615", "18446744073709551616", "+18446744073709551615", "18446744073709551615x", "-18446744073709551615-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed65() {
	for _, s := range []string{"-18446744073709551617", "-18446744073709551616", "-18446744073709551615", "18446744073709551614", "18446744073709551615", "18446744073709551616", "+18446744073709551615", "18446744073709551615x", "-18446744073709551615-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned65() {
	for _, s := range []string{"-1", "0", "1", "36893488147419103230", "36893488147419103231", "36893488147419103232", "+36893488147419103231", "36893488147419103231x", "-36893488147419103231-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed127() {
	for _, s := range []string{"-85070591730234615865843651857942052865", "-85070591730234615865843651857942052864", "-85070591730234615865843651857942052863", "85070591730234615865843651857942052862", "85070591730234615865843651857942052863", "85070591730234615865843651857942052864", "+85070591730234615865843651857942052863", "85070591730234615865843651857942052863x", "-85070591730234615865843651857942052863-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned127() {
	for _, s := range []string{"-1", "0", "1", "170141183460469231731687303715884105726", "170141183460469231731687303715884105727", "170141183460469231731687303715884105728", "+170141183460469231731687303715884105727", "170141183460469231731687303715884105727x", "-170141183460469231731687303715884105727-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed128() {
	for _, s := range []string{"-170141183460469231731687303715884105729", "-170141183460469231731687303715884105728", "-170141183460469231731687303715884105727", "170141183460469231731687303715884105726", "170141183460469231731687303715884105727", "170141183460469231731687303715884105728", "+170141183460469231731687303715884105727", "170141183460469231731687303715884105727x", "-170141183460469231731687303715884105727-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned128() {
	for _, s := range []string{"-1", "0", "1", "340282366920938463463374607431768211454", "340282366920938463463374607431768211455", "340282366920938463463374607431768211456", "+340282366920938463463374607431768211455", "340282366920938463463374607431768211455x", "-340282366920938463463374607431768211455-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func signed129() {
	for _, s := range []string{"-340282366920938463463374607431768211457", "-340282366920938463463374607431768211456", "-340282366920938463463374607431768211455", "340282366920938463463374607431768211454", "340282366920938463463374607431768211455", "340282366920938463463374607431768211456", "+340282366920938463463374607431768211455", "340282366920938463463374607431768211455x", "-340282366920938463463374607431768211455-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func unsigned129() {
	for _, s := range []string{"-1", "0", "1", "680564733841876926926749214863536422910", "680564733841876926926749214863536422911", "680564733841876926926749214863536422912", "+680564733841876926926749214863536422911", "680564733841876926926749214863536422911x", "-680564733841876926926749214863536422911-"} {
		v, err := strconv.Atoi(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrRange), errors.Is(err, strconv.ErrSyntax))
			continue
		}
		fmt.Println(v)
	}
}
func main() {
	signed7()
	unsigned7()
	signed8()
	unsigned8()
	signed9()
	unsigned9()
	signed15()
	unsigned15()
	signed16()
	unsigned16()
	signed17()
	unsigned17()
	signed31()
	unsigned31()
	signed32()
	unsigned32()
	signed33()
	unsigned33()
	signed52()
	unsigned52()
	signed53()
	unsigned53()
	signed54()
	unsigned54()
	signed63()
	unsigned63()
	signed64()
	unsigned64()
	signed65()
	unsigned65()
	signed127()
	unsigned127()
	signed128()
	unsigned128()
	signed129()
	unsigned129()
}
