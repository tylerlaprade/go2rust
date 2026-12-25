package main

import "html/template"

type _ struct{}
type _[T any] struct{ v T }

func _[_ any]() {
	type _ struct{ a int }
	type _ = int
}

var early = func() any {
	type (
		_            = template.HTML
		alias        = template.HTML
		_            int
		_[_ any]     struct{}
		local        struct{ a alias }
		other[T any] struct{ local }
	)
	return box[other[alias]]{}
}()

func (box[T]) Local() any {
	type local struct{ t T }
	return chain[local]{}
}

func odd() {
	show[box[struct {
		A int "q\"b\\s\tt\a\x01\x7f"
		b int "é e\u0301 \u00a0 \U0001F600 \U000e0001 \u200b"
	}]]()
	show[struct {
		b int "é e\u0301 \u00a0 \U0001F600 \U000e0001 \u200b"
	}]()
	if false {
		type unused int
	}
}

type tagged struct {
	A int "k:\"a\\u00e9\" \a\u00a0\x7f\u0301"
}
