// Package lib hands out keys boxed in interfaces.
package lib

func Key() any { return [1]int{1} }

func Pair() any { return [2]string{"a", "b"} }
