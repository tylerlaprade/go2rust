// Package lib defines func types that satisfy interfaces: its own Stepper,
// and ops.Op, whose package it imports.
package lib

import "example.com/funcops/ops"

type Func func(n int) int

func (f Func) Apply(n int) int { return f(n) }
func (f Func) Name() string    { return "func" }
func (f Func) Step(n int) int  { return f(n) + 1 }

type Stepper interface{ Step(n int) int }

var _ ops.Op = Func(nil)

func Twice(s Stepper, n int) int { return s.Step(s.Step(n)) }
