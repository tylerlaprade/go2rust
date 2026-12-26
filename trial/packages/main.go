package main

import (
	"bytes"
	"context"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"crypto/tls"
	"crypto/x509"
	"fmt"
	"io"
	"math/big"
	"os"
	"strings"
	"time"

	"github.com/dgraph-io/ristretto/v2"
	"github.com/dgraph-io/ristretto/v2/z"
	"github.com/klauspost/compress/flate"
	"github.com/klauspost/compress/huff0"
	"github.com/klauspost/compress/s2"
	"github.com/klauspost/compress/zstd"
	"github.com/quic-go/quic-go"
	"github.com/remyoudompheng/bigfft"
	"github.com/sirupsen/logrus"
	"github.com/spf13/viper"
	"github.com/ugorji/go/codec"
	"gonum.org/v1/gonum/mat"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func sample(n int) []byte {
	b := make([]byte, 0, n)
	x := uint32(7)
	for len(b) < n {
		x = x*1664525 + 1013904223
		if x>>28 < 9 && len(b) > 100 {
			from := len(b) - 1 - int(x>>8)%99
			b = append(b, b[from:min(from+int(x>>20)%40+4, len(b))]...)
		} else {
			b = append(b, byte('a'+(x>>16)%23))
		}
	}
	return b[:n]
}

func compress() {
	for _, n := range []int{0, 1, 100, 5000, 300000} {
		data := sample(n)
		check2 := func(name string, got []byte, err error) {
			check(err)
			fmt.Println(name, n, bytes.Equal(got, data))
		}
		got, err := s2.Decode(nil, s2.Encode(nil, data))
		check2("s2", got, err)
		got, err = s2.Decode(nil, s2.EncodeBetter(nil, data))
		check2("s2 better", got, err)
		got, err = s2.Decode(nil, s2.EncodeBest(nil, data))
		check2("s2 best", got, err)
		for _, level := range []zstd.EncoderLevel{zstd.SpeedFastest, zstd.SpeedDefault, zstd.SpeedBestCompression} {
			e, err := zstd.NewWriter(nil, zstd.WithEncoderLevel(level))
			check(err)
			d, err := zstd.NewReader(nil)
			check(err)
			packed := e.EncodeAll(data, nil)
			got, err = d.DecodeAll(packed, nil)
			check2(fmt.Sprint("zstd ", level, " ", len(packed)), got, err)
			d.Close()
		}
		var b bytes.Buffer
		w, err := flate.NewWriter(&b, 6)
		check(err)
		w.Write(data)
		check(w.Close())
		fmt.Printf("flate %x\n", sha256.Sum256(b.Bytes()))
		got, err = io.ReadAll(flate.NewReader(&b))
		check2("flate", got, err)
	}
	data := sample(60000)
	var s huff0.Scratch
	packed, _, err := huff0.Compress4X(data, &s)
	check(err)
	table, rest, err := huff0.ReadTable(packed, nil)
	check(err)
	got, err := table.Decompress4X(rest, len(data))
	check(err)
	fmt.Println("huff0", len(packed), bytes.Equal(got, data))
}

func numbers() {
	a, b := new(big.Int).SetBytes(sample(40000)), new(big.Int).SetBytes(sample(37000))
	p := bigfft.Mul(a, b)
	fmt.Println("bigfft", p.Cmp(new(big.Int).Mul(a, b)))
	fmt.Printf("%x\n", sha256.Sum256(p.Bytes()))
	text := strings.Repeat("9876543210123", 9000)
	fmt.Println("bigfft text", bigfft.FromDecimalString(text).String() == text)
	q, r := new(big.Int).QuoRem(p, new(big.Int).Rsh(a, 77), new(big.Int))
	fmt.Printf("%x\n", sha256.Sum256(append(q.Bytes(), r.Bytes()...)))
	fmt.Printf("%x\n", sha256.Sum256(new(big.Int).Exp(big.NewInt(3), new(big.Int).SetBytes(sample(200)), new(big.Int).SetBytes(sample(301))).Bytes()))
	m := mat.NewDense(4, 4, []float64{4, 1, 2, 3, 1, 5, 6, 7, 2, 6, 9, 8, 3, 7, 8, 12})
	var inverse mat.Dense
	check(inverse.Inverse(m))
	fmt.Printf("%.10f\n", mat.Formatted(&inverse))
	var svd mat.SVD
	fmt.Println(svd.Factorize(m, mat.SVDFull))
	for _, v := range svd.Values(nil) {
		fmt.Printf("%.10f\n", v)
	}
}

type record struct {
	Name  string            `codec:"name"`
	Marks []int             `codec:"marks"`
	Tags  map[string]string `codec:"tags"`
	Next  *record           `codec:"next,omitempty"`
}

func codecs() {
	in := record{"one", []int{1, -2, 3 << 40}, map[string]string{"a": "b", "c": "d"}, &record{Name: "two"}}
	msgpack, json, cbor := &codec.MsgpackHandle{}, &codec.JsonHandle{}, &codec.CborHandle{}
	msgpack.Canonical, json.Canonical, cbor.Canonical = true, true, true
	for _, h := range []codec.Handle{msgpack, json, cbor} {
		var b []byte
		check(codec.NewEncoderBytes(&b, h).Encode(in))
		var out record
		check(codec.NewDecoderBytes(b, h).Decode(&out))
		fmt.Printf("%s %x %v %v\n", h.Name(), b, out.Marks, out.Next.Name)
		var loose map[string]any
		check(codec.NewDecoderBytes(b, h).Decode(&loose))
		fmt.Println(len(loose))
	}
}

func cache() {
	c, err := ristretto.NewCache(&ristretto.Config[string, int]{NumCounters: 1000, MaxCost: 100, BufferItems: 64})
	check(err)
	for i := range 20 {
		c.SetWithTTL(fmt.Sprint("k", i), i, 1, time.Hour)
	}
	c.Wait()
	v, ok := c.Get("k7")
	_, missing := c.Get("none")
	fmt.Println("ristretto", v, ok, missing)
	c.Close()
	fmt.Println(z.MemHashString("go") == z.MemHashString("go"), z.MemHashString("go") == z.MemHashString("og"))
}

func connect() {
	key, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	check(err)
	template := &x509.Certificate{SerialNumber: big.NewInt(1), NotAfter: time.Now().Add(time.Hour), DNSNames: []string{"localhost"}}
	der, err := x509.CreateCertificate(rand.Reader, template, template, &key.PublicKey, key)
	check(err)
	pool := x509.NewCertPool()
	certificate, err := x509.ParseCertificate(der)
	check(err)
	pool.AddCert(certificate)
	for _, suite := range []uint16{tls.TLS_AES_128_GCM_SHA256} {
		server := &tls.Config{Certificates: []tls.Certificate{{Certificate: [][]byte{der}, PrivateKey: key}}, NextProtos: []string{"echo"}}
		l, err := quic.ListenAddr("127.0.0.1:0", server, nil)
		check(err)
		ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
		go func() {
			c, err := l.Accept(ctx)
			check(err)
			s, err := c.AcceptStream(ctx)
			check(err)
			io.Copy(s, s)
			s.Close()
		}()
		c, err := quic.DialAddr(ctx, l.Addr().String(), &tls.Config{RootCAs: pool, ServerName: "localhost", NextProtos: []string{"echo"}}, nil)
		check(err)
		s, err := c.OpenStreamSync(ctx)
		check(err)
		data := sample(200000)
		go func() {
			s.Write(data)
			s.Close()
		}()
		got, err := io.ReadAll(s)
		check(err)
		fmt.Println("quic", bytes.Equal(got, data), c.ConnectionState().TLS.Version == tls.VersionTLS13, suite)
		c.CloseWithError(0, "")
		cancel()
		l.Close()
	}
}

func main() {
	log := logrus.New()
	log.SetOutput(os.Stdout)
	log.SetFormatter(&logrus.TextFormatter{DisableTimestamp: true})
	log.WithFields(logrus.Fields{"count": 3, "name": "a b"}).Warn("logged")
	v := viper.New()
	v.SetConfigType("yaml")
	check(v.ReadConfig(strings.NewReader("server:\n  port: 80\nnames: [x, y]\n")))
	fmt.Println(v.GetInt("server.port"), v.GetStringSlice("names"))
	compress()
	numbers()
	codecs()
	cache()
	connect()
}
