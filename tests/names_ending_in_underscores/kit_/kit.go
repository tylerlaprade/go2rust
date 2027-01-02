package kit_

import "fmt"

const Size_ = 4

var Total_ = 5

type Box_ struct {
	Width_ int `json:"width_"`
	type_  string
	Self_  *Box_ `json:",omitempty"`
}

type Maker_ interface{ Make_(n_ int) Box_ }

func New_(width_ int, type_ string) Box_ { return Box_{Width_: width_, type_: type_} }

func (b_ Box_) Make_(n_ int) Box_ { b_.Width_ += n_; return b_ }

func (b *Box_) String_() string { return fmt.Sprint(b.Width_, b.type_) }

func Pick_[T_ any](x_, x T_, first_ bool) T_ {
	if first_ {
		return x_
	}
	return x
}
