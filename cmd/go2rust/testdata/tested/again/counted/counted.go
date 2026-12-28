// Package counted is built twice: for its own tests, and again on the
// tested copy of the package it imports.
package counted

import "example.com/app/again/used"

var n int

func next() int {
	n++
	return n
}

func Total() int {
	total := used.One()
	total += n + next()*10 + n
	return total
}
