package dep

type Display_ interface{ Show() string }

type Display interface{ Render() string }

func Use(d Display_) string { return "[" + d.Show() + "]" }

func UseOther(d Display) string { return "<" + d.Render() + ">" }
