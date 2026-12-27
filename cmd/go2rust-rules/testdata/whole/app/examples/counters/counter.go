//go:build go1.28

package main

import "sync"

type counter[T ~float64 | ~int64 | ~uint64] = sync.Counter[T]
