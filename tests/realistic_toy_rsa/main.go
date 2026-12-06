// A realistic program: textbook RSA with math/big over fixed primes. It
// derives the keys, encrypts and decrypts a few messages, signs and
// verifies, and shows that a tampered signature fails.
package main

import (
	"errors"
	"fmt"
	"math/big"
	"strings"
)

type PublicKey struct {
	N *big.Int
	E *big.Int
}

type PrivateKey struct {
	PublicKey
	D *big.Int
}

var ErrTooLong = errors.New("message too long for key")

func newKey(p, q *big.Int, e int64) (*PrivateKey, error) {
	one := big.NewInt(1)
	n := new(big.Int).Mul(p, q)
	phi := new(big.Int).Mul(new(big.Int).Sub(p, one), new(big.Int).Sub(q, one))
	E := big.NewInt(e)
	if new(big.Int).GCD(nil, nil, E, phi).Cmp(one) != 0 {
		return nil, fmt.Errorf("e=%d shares a factor with phi", e)
	}
	d := new(big.Int).ModInverse(E, phi)
	return &PrivateKey{PublicKey{n, E}, d}, nil
}

func (k *PublicKey) Encrypt(msg string) (*big.Int, error) {
	m := new(big.Int).SetBytes([]byte(msg))
	if m.Cmp(k.N) >= 0 {
		return nil, fmt.Errorf("encrypt %q: %w", msg, ErrTooLong)
	}
	return new(big.Int).Exp(m, k.E, k.N), nil
}

func (k *PrivateKey) Decrypt(c *big.Int) string {
	return string(new(big.Int).Exp(c, k.D, k.N).Bytes())
}

func (k *PrivateKey) Sign(m *big.Int) *big.Int { return new(big.Int).Exp(m, k.D, k.N) }

func (k *PublicKey) Verify(m, sig *big.Int) bool {
	return new(big.Int).Exp(sig, k.E, k.N).Cmp(m) == 0
}

func main() {
	p, _ := new(big.Int).SetString("170141183460469231731687303715884105727", 10)
	q, _ := new(big.Int).SetString("618970019642690137449562111", 10)
	fmt.Println(p.ProbablyPrime(10), q.ProbablyPrime(10), p.BitLen()+q.BitLen())
	if _, err := newKey(p, q, 3); err != nil {
		fmt.Println("error:", err)
	}
	key, err := newKey(p, q, 65537)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("n has", len(key.N.String()), "digits; d mod 1000 =", new(big.Int).Mod(key.D, big.NewInt(1000)))
	for _, msg := range []string{"hi", "go to rust", strings.Repeat("x", 40)} {
		c, err := key.Encrypt(msg)
		if err != nil {
			fmt.Println(err, errors.Is(err, ErrTooLong))
			continue
		}
		fmt.Printf("%q -> %s... -> %q\n", msg, c.Text(16)[:12], key.Decrypt(c))
	}
	digest := big.NewInt(123456789)
	sig := key.Sign(digest)
	fmt.Println("verify:", key.Verify(digest, sig))
	sig.Add(sig, big.NewInt(1))
	fmt.Println("tampered:", key.Verify(digest, sig))
}
