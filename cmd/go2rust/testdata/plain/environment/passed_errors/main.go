package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
)

func prepare() error {
	if err := os.Mkdir("saves", 0755); err != nil {
		return err
	}
	return os.MkdirAll("saves/old/first", 0755)
}

func save(name string) error {
	file, err := os.Create("saves/game")
	if err != nil {
		return fmt.Errorf("saving %s: %w", name, err)
	}
	defer file.Close()
	if _, err := file.WriteString("first\n"); err != nil {
		return err
	}
	out := bufio.NewWriter(file)
	out.WriteString(name)
	out.WriteString("\n")
	if err := out.Flush(); err != nil {
		return err
	}
	return nil
}

func show() (int, error) {
	file, err := os.Open("saves/game")
	if err != nil {
		return 0, err
	}
	defer file.Close()
	count := 0
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
		count++
	}
	if err := lines.Err(); err != nil {
		return count, err
	}
	return count, nil
}

func read() error {
	file, err := os.Open("made")
	if err != nil {
		return err
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
	}
	if err := lines.Err(); err != nil {
		return err
	}
	return errors.New("a folder has lines")
}

func round(n int) error {
	if err := prepare(); err != nil {
		fmt.Println("prepare:", err)
	}
	if err := save("näme"); err != nil {
		return err
	}
	count, err := show()
	if err != nil {
		return err
	}
	fmt.Println(n, count)
	if err := os.WriteFile("closed/note", []byte("hello"), 0600); err != nil {
		fmt.Println("note:", err)
	}
	if err := read(); err != nil {
		fmt.Println("read:", err)
	}
	if n == 1 {
		if err := os.Remove("saves/game"); err != nil {
			return err
		}
		return os.Remove("saves")
	}
	return nil
}

func main() {
	if _, err := show(); err != nil {
		fmt.Println("show:", err)
	}
	for n := range 2 {
		if err := round(n); err != nil {
			fmt.Fprintln(os.Stderr, "round:", err)
			os.Exit(1)
		}
	}
}
