package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"os/user"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

func main() {
	if len(os.Args) > 1 {
		fmt.Printf("%q\n", os.Args[1:])
		return
	}
	exe, err := os.Executable()
	fmt.Println(filepath.IsAbs(exe), err)
	dir, err := os.MkdirTemp("", "x")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir)
	fmt.Println(os.WriteFile(filepath.Join(dir, "a"), []byte("hi"), 0o600))
	es, err := os.ReadDir(dir)
	fmt.Println(len(es), es[0].Name(), err)
	deep := filepath.Join(dir, strings.Repeat("a directory with spaces/", 12))
	fmt.Println(os.MkdirAll(deep, 0o700))
	path := filepath.Join(deep, "café.txt")
	fmt.Println(os.WriteFile(path, []byte("one\r\ntwo\n"), 0o600))
	data, err := os.ReadFile(path)
	fmt.Printf("%q %v\n", data, err)
	for _, mode := range []os.FileMode{0o400, 0o600} {
		fmt.Println(os.Chmod(path, mode))
		info, err := os.Stat(path)
		if err != nil {
			panic(err)
		}
		fmt.Println(info.Mode().Perm()&0o200 != 0)
	}
	out, err := exec.Command(exe, "from child", "", `a"b`, `café with spaces\`).CombinedOutput()
	fmt.Printf("%q %v\n", out, err)
	u, err := user.Current()
	fmt.Println(u != nil && u.HomeDir != "", err)
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { fmt.Fprint(w, "ok "+r.URL.Path) }))
	defer srv.Close()
	var wg sync.WaitGroup
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			res, err := http.Get(srv.URL + "/p")
			if err != nil {
				fmt.Println(err)
				return
			}
			b, _ := io.ReadAll(res.Body)
			res.Body.Close()
			if string(b) != "ok /p" {
				fmt.Println("bad", string(b))
			}
		}()
	}
	wg.Wait()
	time.Sleep(10 * time.Millisecond)
	fmt.Println("done")
}
