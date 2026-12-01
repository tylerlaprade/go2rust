package dep

func Show(err error) string { return err.Error() }

func ShowAll(errs ...error) string {
	s := ""
	for _, e := range errs {
		s += e.Error() + ";"
	}
	return s
}

func Same(a, b error) bool { return a == b }
