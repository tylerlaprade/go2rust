package fails

import "testing"

func TestHalf(t *testing.T) {
	for _, n := range []int{2, 3} {
		t.Run("of", func(t *testing.T) {
			if got := Half(n) * 2; got != n {
				t.Errorf("Half(%d) * 2 = %d", n, got)
			}
		})
	}
}

func TestStops(t *testing.T) {
	t.Fatal("stopped")
	t.Log("never")
}
