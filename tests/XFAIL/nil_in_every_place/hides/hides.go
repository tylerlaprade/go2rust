package hides

const nil = 3

type Pair struct{ nil, other int }

func Sum(p Pair) int { return p.nil + p.other + nil }

func Make(n int) Pair { return Pair{nil: n, other: nil} }

func Local(nil string) string {
	for _, nil := range []string{nil, "b"} {
		if nil == "b" {
			return nil + "!"
		}
	}
	return nil
}
