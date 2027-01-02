//go:build !linux

package refuse

func Possible() bool { return false }

func Threads() {}
