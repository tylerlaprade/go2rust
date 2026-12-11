package main

import (
	"fmt"
	"reflect"
)

type Account struct {
	Owner   string
	Balance int
}

func (a Account) Describe(prefix string) string { return fmt.Sprintf("%s%s has %d", prefix, a.Owner, a.Balance) }
func (a *Account) Deposit(n int) int           { a.Balance += n; return a.Balance }
func (a Account) Split() (string, int)          { return a.Owner, a.Balance }
func (a Account) private() {}

type Shape interface {
	Area() float64
	Scale(k float64, names ...string) (Shape, error)
	id() int
}

func main() {
	t := reflect.TypeOf(Account{})
	pt := reflect.TypeOf(&Account{})
	fmt.Println(t.NumMethod(), pt.NumMethod())
	for i := 0; i < pt.NumMethod(); i++ {
		m := pt.Method(i)
		fmt.Println(i, m.Name, m.Index, m.PkgPath == "", m.IsExported(), m.Type, m.Type.NumIn(), m.Type.In(0))
	}
	m, ok := t.MethodByName("Describe")
	fmt.Println(ok, m.Name, m.Type)
	out := m.Func.Call([]reflect.Value{reflect.ValueOf(Account{"ann", 5}), reflect.ValueOf("> ")})
	fmt.Println(out[0].String())

	acc := &Account{"bo", 1}
	dm, _ := pt.MethodByName("Deposit")
	dm.Func.Call([]reflect.Value{reflect.ValueOf(acc), reflect.ValueOf(41)})
	fmt.Println(acc.Balance)

	split := t.Method(1).Func.Interface().(func(Account) (string, int))
	fmt.Println(split(Account{"cy", 3}))
	_, found := t.MethodByName("private")
	_, missing := t.MethodByName("Deposit")
	fmt.Println(found, missing)

	// An interface type's methods: their function types, no Func, and
	// unexported ones counted.
	it := reflect.TypeOf((*Shape)(nil)).Elem()
	fmt.Println(it.NumMethod())
	for i := 0; i < it.NumMethod(); i++ {
		m := it.Method(i)
		fmt.Println(m.Name, m.Type, m.PkgPath, m.Func.IsValid())
	}
	sm, ok := it.MethodByName("Scale")
	fmt.Println(sm.Type, ok)

	// The reflect.Type interface is the descriptor's: all its methods.
	var rt reflect.Type = t
	var anyT any = rt
	_, isType := anyT.(reflect.Type)
	fmt.Println(isType, rt.Name())
}
