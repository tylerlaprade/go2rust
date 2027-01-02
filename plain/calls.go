package plain

import "strings"

var braced = strings.NewReplacer("{", "{{", "}", "}}").Replace

func shape(flag, width, verb string) string {
	switch {
	case verb == "q":
		return "{:?}"
	case verb == "":
		return "%"
	case flag == "-" && width != "":
		return "{:<" + width + "}"
	case flag == "+" || flag == "0" || flag == "+0":
		return "{:" + strings.TrimSuffix(flag, "0") + strings.Repeat("0", min(len(width), strings.Count(flag, "0"))) + width + "}"
	case width != "" && verb != "d":
		return "{:>" + width + "}"
	case width != "":
		return "{:" + width + "}"
	}
	return "{}"
}
