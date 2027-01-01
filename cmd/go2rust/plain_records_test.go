package main

import "testing"

func TestPlainRecords(t *testing.T) {
	plainProgramsMatchGo(t, plainPrograms(t, "records"), "dev", "release")
}
