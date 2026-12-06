// Package dice rolls dice with math/rand/v2, imported by its path, whose
// last element is v2 while the package is named rand.
package dice

import "math/rand/v2"

// Roll returns a roll of a die with sides sides, from r.
func Roll(r *rand.Rand, sides int) int {
	return r.IntN(sides) + 1
}

// Seeded returns a generator with a fixed seed.
func Seeded(seed uint64) *rand.Rand {
	return rand.New(rand.NewPCG(seed, seed))
}
