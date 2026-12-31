package main

import (
	"os"
	"runtime/debug"
)

const memoryLimit = 5 << 30

func limitMemory() {
	if os.Getenv("GOMEMLIMIT") == "" {
		debug.SetMemoryLimit(memoryLimit)
	}
}
