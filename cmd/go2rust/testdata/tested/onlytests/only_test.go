package onlytests

import "testing"

func TestOnly(t *testing.T) {
	top := int8(127)
	t.Log("here", t.Name(), top+1)
}
