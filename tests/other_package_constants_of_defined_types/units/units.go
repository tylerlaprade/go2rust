package units

type Currency string

const (
	USD Currency = "USD"
	EUR Currency = "EUR"
)

const Default = USD + "-default"

type Flag bool

const On Flag = true

func (f Flag) String() string {
	if f {
		return "on"
	}
	return "off"
}

type Ratio float64

const Half Ratio = 0.5

func Label(c Currency) string { return "<" + string(c) + ">" }

func Width() int { return len(USD) + len(Default) }
