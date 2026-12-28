package embedded

import (
	"embed"
	"testing"
)

//go:embed testdata/word.txt
var word string

//go:embed testdata
var folder embed.FS

func TestEmbedded(t *testing.T) {
	entries, err := folder.ReadDir("testdata")
	t.Logf("%q %v %v", word, entries, err)
}

func TestMoves(t *testing.T) { t.Chdir(t.TempDir()) }
