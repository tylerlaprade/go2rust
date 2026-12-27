package starts

var Names []string

func Add(name string) int {
	Names = append(Names, name)
	return len(Names)
}
