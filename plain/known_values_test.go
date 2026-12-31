package plain

import (
	"strings"
	"testing"
)

func TestOnlyAFunctionWhoseValuesAreKnownLowersALint(t *testing.T) {
	const overflows, panics = "#[warn(arithmetic_overflow)]", "#[warn(unconditional_panic)]"
	for body, want := range map[string]string{
		`a := int8(127); fmt.Println(a + 1)`:                                         overflows,
		`a := int8(100); a *= 2; fmt.Println(a)`:                                     overflows,
		`a := int8(127); a++; fmt.Println(a)`:                                        overflows,
		`a := int8(-128); fmt.Println(-a)`:                                           overflows,
		`var a uint8; fmt.Println(a - 1)`:                                            overflows,
		`a, b := int8(100), int8(2); fmt.Println(a * b)`:                             overflows,
		`a := 356; fmt.Println(int8(a) * 2)`:                                         overflows,
		`a := int8(127); if len(os.Args) > 5 { a = a + 1 }; fmt.Println(a)`:          overflows,
		`a := [2]int8{1: 127}; fmt.Println(a[1] + 1)`:                                overflows,
		`p := pair{b: 127}; fmt.Println(p.b + 1)`:                                    overflows,
		`var p pair; p.a = 127; fmt.Println(p.a + 1)`:                                overflows,
		`var a uint8; fmt.Println(7 / a)`:                                            panics,
		`a, i := [2]int{1, 2}, 5; fmt.Println(a[i])`:                                 panics,
		`a := int8(126); fmt.Println(a + 1)`:                                         "",
		`a := 1; fmt.Println(a + 1)`:                                                 "",
		`a := int8(len(os.Args)); fmt.Println(a + 127)`:                              "",
		`a := int8(127); if len(os.Args) > 5 { a = 1 }; fmt.Println(a + 1)`:          "",
		`a := int8(100); for i := 0; i < 3; i++ { a = a / 2 }; fmt.Println(a + 100)`: "",
		`a, i := []int{1, 2}, 5; fmt.Println(a[i])`:                                  "",
		`a := [2]int8{127, 1}; a[len(os.Args)-1] = 1; fmt.Println(a[0] + 1)`:         "",
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\"; \"os\")\ntype pair struct{ a, b int8 }\nfunc main() { fmt.Println(len(os.Args)); "+body+" }"))
		if len(out.Refusals) != 0 {
			t.Errorf("%s: %v", body, out.Refusals)
			continue
		}
		var got []string
		for _, line := range strings.Split(out.Files[0].Rust, "\n") {
			if strings.HasPrefix(line, "#[warn(") {
				got = append(got, line)
			}
		}
		if strings.Join(got, "\n") != want {
			t.Errorf("%s: %q, not %q in\n%s", body, got, want, rendered(out))
		}
	}
}
