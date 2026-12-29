package main

import (
	"bytes"
	"crypto"
	_ "crypto/md5"
	_ "crypto/sha1"
	_ "crypto/sha256"
	"crypto/sha3"
	_ "crypto/sha512"
	"database/sql"
	"errors"
	"fmt"
	"image"
	"image/color"
	_ "image/gif"
	_ "image/jpeg"
	"image/png"
	"mime"
	"net"
	"net/http"
	"net/http/httptest"
	_ "net/http/pprof"
	"os"
	"os/exec"
	"sort"
	"strings"
	"time"
	_ "time/tzdata"
)

func main() {
	if len(os.Args) > 1 {
		fmt.Println("out")
		fmt.Fprintln(os.Stderr, "err")
		os.Exit(3)
	}
	for h := crypto.Hash(1); h < 22; h++ {
		if h.Available() {
			fmt.Printf("%v %x\n", h, h.New().Sum(nil))
		}
	}
	fmt.Printf("%x\n", sha3.Sum256(nil))
	_, err := sql.Open("none", "")
	fmt.Println(err, sql.Drivers())
	var b bytes.Buffer
	m := image.NewPaletted(image.Rect(0, 0, 2, 2), color.Palette{color.Black, color.White})
	png.Encode(&b, m)
	_, name, err := image.Decode(&b)
	fmt.Println(name, err)
	_, _, err = image.Decode(strings.NewReader("GIF89a"))
	fmt.Println(err)
	_, _, err = image.Decode(strings.NewReader("\xff\xd8"))
	fmt.Println(err)
	fmt.Println(mime.TypeByExtension(".html"))
	s := httptest.NewServer(http.DefaultServeMux)
	r, err := http.Get(s.URL + "/debug/pprof/cmdline")
	fmt.Println(r.Status, err, r.Header.Get("Content-Type"))
	s.Close()
	z, err := time.LoadLocation("Asia/Kathmandu")
	fmt.Println(time.Unix(0, 0).In(z), err)
	self, err := os.Executable()
	fmt.Println(err)
	child := exec.Command(self, "child")
	out, err := child.CombinedOutput()
	fmt.Printf("%q %v\n", out, err)
	var ee *exec.ExitError
	fmt.Println(errors.As(err, &ee), ee.ExitCode())
	_, err = net.Dial("tcp", "127.0.0.1:1")
	var failed *net.OpError
	fmt.Println(errors.As(err, &failed), failed.Op, failed.Addr, failed.Timeout())
	late := net.Dialer{Deadline: time.Now().Add(-time.Hour)}
	_, err = late.Dial("tcp", "127.0.0.1:1")
	fmt.Println(errors.Is(err, os.ErrDeadlineExceeded), err)
	l, _ := net.Listen("tcp", "127.0.0.1:0")
	l.(*net.TCPListener).SetDeadline(time.Now())
	_, err = l.Accept()
	fmt.Println(errors.Is(err, os.ErrDeadlineExceeded), err.(net.Error).Timeout())
	env := os.Environ()
	sort.Strings(env)
	fmt.Println(len(env) > 0, len(os.Args))
}
