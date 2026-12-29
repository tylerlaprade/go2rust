package setup

import (
	"flag"
	"fmt"
	"os"
	"testing"
)

var word = flag.String("word", "none", "a word")

func TestMain(m *testing.M) {
	flag.Parse()
	fmt.Println("before", *word)
	code := m.Run()
	fmt.Println("after", code)
	os.Exit(code)
}

func TestWord(t *testing.T) { t.Log(*word, len(flag.Args())) }
