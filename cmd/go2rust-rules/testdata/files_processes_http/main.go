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
	"sync"
	"time"
)

func main() {
	if len(os.Args) == 3 {
		fmt.Println(os.Args[1], os.Args[2])
		return
	}
	exe, err := os.Executable()
	fmt.Println(filepath.IsAbs(exe), err)
	dir, _ := os.MkdirTemp("", "x")
	defer os.RemoveAll(dir)
	fmt.Println(os.WriteFile(filepath.Join(dir, "a"), []byte("hi"), 0o600))
	es, err := os.ReadDir(dir)
	fmt.Println(len(es), es[0].Name(), err)
	out, err := exec.Command(exe, "from", "child").CombinedOutput()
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
