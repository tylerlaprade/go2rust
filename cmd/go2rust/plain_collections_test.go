package main

import "testing"

func TestPlainCollections(t *testing.T) {
	plainProgramsMatchGo(t, plainPrograms(t, "collections"), "dev", "release")
}
