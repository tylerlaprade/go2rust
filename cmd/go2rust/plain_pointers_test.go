package main

import "testing"

func TestPlainPointers(t *testing.T) {
	plainProgramsMatchGo(t, plainPrograms(t, "pointers"), "dev", "release")
}
