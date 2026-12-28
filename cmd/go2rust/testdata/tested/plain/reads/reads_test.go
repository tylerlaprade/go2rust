package reads

import (
	"os"
	"testing"
)

func TestReads(t *testing.T) {
	if _, err := os.Stat("words.txt"); err != nil {
		return
	}
	if _, err := os.Stat("nothing.txt"); err == nil {
		t.Error("nothing.txt is there")
	}
}

func TestLists(t *testing.T) {
	if _, err := os.ReadDir(".."); err != nil {
		t.Error(err)
	}
}
