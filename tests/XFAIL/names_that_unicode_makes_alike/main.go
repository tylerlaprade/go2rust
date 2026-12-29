package main

import (
	"fmt"
	"reflect"
	"runtime"
	"strings"

	K "go2rust/tests/XFAIL/names_that_unicode_makes_alike/cold"
	K "go2rust/tests/XFAIL/names_that_unicode_makes_alike/warm"
)

const Ω, Ω = "omega", "ohm"

var Å, Å = 1, 2

type Unit struct {
	K, K int
	각    string
	각  string
}

type Σ interface {
	K() string
	K() string
}

func (u Unit) NameK() string { return "kelvin" }
func (u Unit) NameK() string { return "letter" }

type pair[K, K any] struct {
	first  K
	second K
}

type Ångström int
type Ångström string

func (a Ångström) K() string { return "number K" }
func (a Ångström) K() string { return "number kelvin" }
func (a Ångström) K() string { return "text K" }
func (a Ångström) K() string { return "text kelvin" }

func workK() string { return caller() }
func workK() string { return caller() }

func caller() string {
	pc, _, _, _ := runtime.Caller(1)
	name := runtime.FuncForPC(pc).Name()
	return name[strings.LastIndex(name, ".")+1:]
}

func results(n int) (K, K int) {
	defer func() { K += 100 }()
	K, K = n, n+1
	{
		K := 50
		K += K
	}
	return
}

func twoAtOnce(KKK, KKK, KKK int) string {
	return fmt.Sprint(KKK, KKK, KKK)
}

func jumps() (seen []string) {
	n := 0
K:
	for i := range 3 {
	K:
		for j := range 3 {
			switch {
			case j == 1 && i == 0:
				continue K
			case j == 1 && i == 1:
				break K
			case i == 2:
				break K
			}
			seen = append(seen, fmt.Sprint(i, j))
		}
		seen = append(seen, "inner loop done")
	}
Ω:
	n++
	if n < 3 {
		goto Ω
	}
	return append(seen, fmt.Sprint(n))
}

func main() {
	K, K := K.Degrees, K.Degrees
	fmt.Println(K, K)
	add := func() { K++; K += 2 }
	add()
	fmt.Println(K, K, Ω, Ω, Å, Å)

	u := Unit{K: 1, K: 2, 각: "whole", 각: "parts"}
	p := &u.K
	*p += 10
	u.K--
	fmt.Println(u.K, u.K, u.각, u.각, u.NameK(), u.NameK())
	fmt.Printf("%+q\n", fmt.Sprintf("%+v", u))
	for i := range reflect.TypeFor[Unit]().NumField() {
		fmt.Printf("%+q\n", reflect.TypeFor[Unit]().Field(i).Name)
	}

	both := pair[int, string]{first: 3, second: "three"}
	fmt.Println(both.first, both.second)
	anonymous := struct{ K, K int }{K: 4, K: 5}
	fmt.Println(anonymous.K, anonymous.K)
	for _, s := range []Σ{Ångström(1), Ångström("one")} {
		fmt.Printf("%+q %s, %s\n", fmt.Sprintf("%T", s), s.K(), s.K())
	}
	fmt.Printf("%+q %+q\n", workK(), workK())
	fmt.Println(results(1))
	fmt.Println(twoAtOnce(1, 2, 3))
	fmt.Println(jumps())
}
