package quiet

import (
	"io"
	"os"
)

var real, r, w = os.Stdout, (*os.File)(nil), (*os.File)(nil)

func Hold() {
	r, w, _ = os.Pipe()
	os.Stdout = w
}

func Release() string {
	w.Close()
	os.Stdout = real
	got, _ := io.ReadAll(r)
	return string(got)
}
