package counts

type limits struct{ low, high int }

var (
	total int
	names = []string{"one", "two"}
	kept  = limits{1, 9}
)

func Add(n int) { total += n }

func Total() int { return total }

func Kept() (int, int) { return kept.low, kept.high }
