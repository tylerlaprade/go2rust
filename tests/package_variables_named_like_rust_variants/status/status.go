package status

import "errors"

var (
	Err  = errors.New("status: failed")
	Ok   = "ok"
	None = -1
	Some = []string{"a", "b"}
)

func Check(n int) error {
	if n == None {
		return Err
	}
	return nil
}
