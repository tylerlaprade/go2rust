// Package lib hands out keys boxed in interfaces.
package lib

func Key() any { return [1]int{1} }

func Pair() any { return [2]string{"a", "b"} }

// Slice hands out a value no map key can hold.
func Slice() any { return []int{1} }
