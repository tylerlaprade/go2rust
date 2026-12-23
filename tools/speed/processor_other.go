//go:build !linux

package main

import "runtime"

func processor() string { return runtime.GOARCH }
