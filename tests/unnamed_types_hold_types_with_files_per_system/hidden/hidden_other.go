//go:build !linux

package hidden

func (i inner) Name() string { return i.name }
