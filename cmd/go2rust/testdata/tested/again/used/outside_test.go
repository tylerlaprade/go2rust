package used_test

import (
	"testing"

	"example.com/app/again/counted"
)

func TestTotal(t *testing.T) { t.Log(counted.Total()) }
