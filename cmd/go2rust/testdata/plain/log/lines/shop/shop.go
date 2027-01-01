package shop

import "log"

func Open(name string) int {
	log.Println("opening", name)
	return len(name)
}
