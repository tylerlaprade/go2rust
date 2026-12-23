package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"reflect"

	kit "example.com/under/kit_"
)

const v_, x, x_ = 3, 10, 20

type clone_ struct{ clone, clone_ int }

type holder struct {
	kit.Box_
	r_, r int
}

func (h *holder) set(v_ int, v__ holder) { h.r = v_; h.r_ = v__.r_ }

func (h *holder) hide(x, x_ int) { h.r = x; h.r_ = x_ }

func named_() (err_ error, n_, result0_ int) {
	defer func() { n_++; result0_-- }()
	if err_ := errors.New("inner"); err_ != nil {
		return err_, 1, 2
	}
	return
}

func unnamed_(result0_ int) (int, error) {
	result0 := result0_ * 2
	return result0 + result0_, nil
}

func main() {
	b := kit.New_(kit.Size_, "t")
	var m_ kit.Maker_ = b
	h := &holder{Box_: m_.Make_(kit.Total_), r_: 1, r: 2}
	h.set(7, holder{r_: 8})
	fmt.Printf("%+v %v %T\n", *h, h.String_(), h.Box_)
	h.hide(x_, v_)
	fmt.Println(h.r, h.r_, x, x_, v_)
	text, err := json.Marshal(h)
	fmt.Println(string(text), err)
	t := reflect.TypeOf(h)
	for i := range t.NumMethod() {
		fmt.Println(t.Method(i).Name, t.Method(i).Type)
	}
	for i := range t.Elem().NumField() {
		fmt.Println(t.Elem().Field(i).Name)
	}
	fmt.Println(reflect.ValueOf(b).MethodByName("Make_").Call([]reflect.Value{reflect.ValueOf(6)})[0].Field(0).Int())
	fmt.Printf("%+v %T\n", clone_{1, 2}, clone_{})
	fmt.Println(named_())
	fmt.Println(unnamed_(4))
	fmt.Println(kit.Pick_("a", "b", true), kit.Pick_(1, 2, false))
	f_, f := h.Make_, kit.Box_.Make_
	fmt.Println(f_(1).Width_, f(b, 2).Width_)
loop_:
	for i_ := 0; ; i_++ {
		for i__ := range 3 {
			if i_+i__ == 3 {
				fmt.Println(i_, i__)
				break loop_
			}
		}
	}
}
