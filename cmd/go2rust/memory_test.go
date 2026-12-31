package main

import (
	"math"
	"runtime/debug"
	"testing"
)

func TestTheTranslatorLimitsItsMemoryUnlessTheUserDoes(t *testing.T) {
	before := debug.SetMemoryLimit(-1)
	t.Cleanup(func() { debug.SetMemoryLimit(before) })
	for _, c := range []struct {
		asked       string
		read, limit int64
	}{
		{"", math.MaxInt64, memoryLimit},
		{"off", math.MaxInt64, math.MaxInt64},
		{"3GiB", 3 << 30, 3 << 30},
		{"9GiB", 9 << 30, 9 << 30},
	} {
		t.Setenv("GOMEMLIMIT", c.asked)
		debug.SetMemoryLimit(c.read)
		limitMemory()
		if limit := debug.SetMemoryLimit(-1); limit != c.limit {
			t.Errorf("GOMEMLIMIT=%q leaves a limit of %d, not %d", c.asked, limit, c.limit)
		}
	}
}
