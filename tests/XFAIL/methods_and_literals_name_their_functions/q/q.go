package q

type Base struct{ N int }

func (b Base) hidden() int   { return b.N }
func (b Base) Shown() int    { return b.N }
func (b *Base) Change(n int) { b.N = n }

type Hidden interface{ hidden() int }

func Names() (func(Hidden) int, func(Base) int) { return Hidden.hidden, Base.hidden }
func Of(b Base) func() int                      { return b.hidden }
