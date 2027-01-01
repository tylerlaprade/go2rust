package main

import (
	"errors"
	"fmt"
	"log"
	"os"
	"strconv"
)

func counted(n int) (int, error) {
	if n < 2 {
		return 0, fmt.Errorf("%d arguments, not one", n-1)
	}
	return n, nil
}

func checked(n int) error {
	if n > 2 {
		return errors.New("too many\n")
	}
	return nil
}

func main() {
	log.SetFlags(0)
	seven, err := strconv.Atoi("7")
	if err != nil {
		log.Fatal(err)
	}
	count, err := counted(len(os.Args))
	if err != nil {
		log.Println("stopped", err, seven)
		log.Fatal(err)
	}
	err = checked(count)
	if err != nil {
		log.Print(1, err)
		log.Printf("it is %v", err)
		log.Panic(err)
	}
	log.Println("done", count+seven)
}
