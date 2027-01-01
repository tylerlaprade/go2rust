package main

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
)

type save struct {
	folder string
	id     int
}

var best = "made/best"
var last = ending(7)

func ending(n int) string {
	return fmt.Sprintf("%d\x00", n)
}

func prepare(path string) error {
	err := os.Mkdir(path, 0755)
	if err != nil {
		return err
	}
	return nil
}

func (s save) store(text string) error {
	path := fmt.Sprintf("%s/%v.json", s.folder, s.id)
	if err := os.WriteFile(path, []byte(text), 0644); err != nil {
		return fmt.Errorf("save %d: %w", s.id, err)
	}
	return nil
}

func write(name string) {
	file, err := os.Create(name + ".txt")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	name = "other"
	if _, err := file.WriteString("one\ntwo\n"); err != nil {
		fmt.Println(err)
	}
	fmt.Println(name)
}

func read(name string) {
	file, err := os.Open(name)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	name += " was read"
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
	}
	if err := lines.Err(); err != nil {
		fmt.Println(err)
	}
	fmt.Println(name)
}

func main() {
	long := ""
	for range 300 {
		long += "n"
	}
	for _, part := range []string{"made/new", "made", "made/new/deep/er", "input/x", "ü b", "a\x00b", "\x00", "made/c\x00/d", "lost/\x00", long} {
		fmt.Println(part)
		if err := prepare(part); err != nil {
			fmt.Println(err)
		}
		if err := (save{part, len(part)}).store("text of " + part); err != nil {
			fmt.Println(err)
		}
		write(part)
		read(part)
		read(part + ".txt")
		read(filepath.Join("made", part))
		if _, err := os.Lstat(part); err != nil {
			fmt.Println("nothing there")
		}
		if _, err := os.Stat(part + ".txt"); err != nil {
			fmt.Println("no text there")
		}
		if err := os.MkdirAll(part+"/x/y", 0755); err != nil {
			fmt.Println(err)
		}
		if err := os.Remove(part); err != nil {
			fmt.Println(err)
		}
	}
	read("")
	if err := prepare(""); err != nil {
		fmt.Println(err)
	}
	for _, path := range []string{best, last} {
		if err := os.WriteFile(path, []byte("b"), 0600); err != nil {
			fmt.Println(err)
		}
	}
	if err := os.MkdirAll(best, 0755); err != nil {
		fmt.Println(err)
	}
	if err := os.Remove(last); err != nil {
		fmt.Println(err)
	}
}
