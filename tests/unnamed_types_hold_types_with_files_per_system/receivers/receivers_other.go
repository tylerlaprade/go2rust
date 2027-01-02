//go:build !linux

package receivers

func (a *Account) Name() string { return a.Owner }
