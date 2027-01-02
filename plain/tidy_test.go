package plain

import "testing"

func TestOnlyWholeNumbersThatCanOverflowNeedTheSetting(t *testing.T) {
	for statement, needed := range map[string]bool{
		"println(a)":                      false,
		"println(-1)":                     false,
		"println(s + s)":                  false,
		"s += s":                          false,
		"println(a / 2)":                  false,
		"println(a << 3)":                 false,
		"for x := range a { println(x) }": false,
		"println(a + a)":                  true,
		"println(a - 1)":                  true,
		"println(a * 2)":                  true,
		"println(-a)":                     true,
		"a += 1":                          true,
		"a -= 1":                          true,
		"a *= 1":                          true,
		"a++":                             true,
		"println(s[a-1])":                 true,
	} {
		p := checked(t, "package main;func f(a int,s string){"+statement+"}")
		if calculates(p) != needed {
			t.Errorf("%s: want %v", statement, needed)
		}
	}
}
