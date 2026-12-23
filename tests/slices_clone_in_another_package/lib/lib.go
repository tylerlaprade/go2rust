package lib

import "slices"

type Writer struct {
	dict  []byte
	names []string
}

func New(dict []byte, names []string) *Writer {
	w := &Writer{}
	w.dict = slices.Clone(dict)
	w.names = slices.Clone(names)
	return w
}

func (w *Writer) Dict() []byte {
	return w.dict
}

func (w *Writer) Names() []string {
	return slices.Clone(w.names)
}
