package main

import (
	"bytes"
	"crypto/ecdsa"
	"crypto/ed25519"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/rsa"
	"errors"
	"fmt"
	"strings"
	"time"

	"github.com/golang-jwt/jwt/v5"
)

type claims struct {
	Role string `json:"role"`
	jwt.RegisteredClaims
}

func main() {
	at := time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	clock := jwt.WithTimeFunc(func() time.Time { return at })
	secret := []byte("secret")
	key := func(*jwt.Token) (any, error) { return secret, nil }
	c := claims{"admin", jwt.RegisteredClaims{Issuer: "test", Subject: "ann", Audience: jwt.ClaimStrings{"a", "b"}, ExpiresAt: jwt.NewNumericDate(at.Add(time.Hour)), IssuedAt: jwt.NewNumericDate(at), ID: "1"}}
	for _, m := range []jwt.SigningMethod{jwt.SigningMethodHS256, jwt.SigningMethodHS384, jwt.SigningMethodHS512} {
		s, err := jwt.NewWithClaims(m, c).SignedString(secret)
		fmt.Println(s, err)
		var back claims
		t, err := jwt.ParseWithClaims(s, &back, key, clock, jwt.WithIssuer("test"), jwt.WithAudience("b"))
		fmt.Println(t.Valid, t.Method.Alg(), t.Header, back.Role, back.Audience, back.ExpiresAt, err)
	}
	s, _ := jwt.NewWithClaims(jwt.SigningMethodHS256, c).SignedString(secret)
	try := func(name, s string, options ...jwt.ParserOption) {
		_, err := jwt.Parse(s, key, append([]jwt.ParserOption{clock}, options...)...)
		fmt.Println(name, err, errors.Is(err, jwt.ErrTokenExpired), errors.Is(err, jwt.ErrTokenSignatureInvalid), errors.Is(err, jwt.ErrTokenMalformed))
	}
	try("good", s)
	try("expired", s, jwt.WithTimeFunc(func() time.Time { return at.Add(2 * time.Hour) }))
	try("leeway", s, jwt.WithTimeFunc(func() time.Time { return at.Add(time.Hour + time.Second) }), jwt.WithLeeway(time.Minute))
	try("tampered", s[:len(s)-3]+"AAA")
	try("parts", "a.b")
	try("base64", "!.!.!")
	try("issuer", s, jwt.WithIssuer("other"), jwt.WithSubject("bob"))
	try("method", s, jwt.WithValidMethods([]string{"RS256"}))
	none, _ := jwt.NewWithClaims(jwt.SigningMethodNone, jwt.MapClaims{"a": 1}).SignedString(jwt.UnsafeAllowNoneSignatureType)
	try("none", none)
	t, _, err := jwt.NewParser(jwt.WithJSONNumber()).ParseUnverified(s, jwt.MapClaims{})
	fmt.Printf("%v %T %v\n", t.Claims, t.Claims.(jwt.MapClaims)["exp"], err)

	private := ed25519.NewKeyFromSeed(bytes.Repeat([]byte{1}, 32))
	s, err = jwt.NewWithClaims(jwt.SigningMethodEdDSA, c).SignedString(private)
	fmt.Println(s, err)
	_, err = jwt.Parse(s, func(*jwt.Token) (any, error) { return private.Public(), nil }, clock)
	fmt.Println(err)
	r, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		panic(err)
	}
	e, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	if err != nil {
		panic(err)
	}
	for _, k := range []struct {
		method          jwt.SigningMethod
		private, public any
	}{{jwt.SigningMethodRS256, r, &r.PublicKey}, {jwt.SigningMethodPS512, r, &r.PublicKey}, {jwt.SigningMethodES256, e, &e.PublicKey}, {jwt.SigningMethodES256, r, nil}} {
		s, err := jwt.NewWithClaims(k.method, c).SignedString(k.private)
		if err != nil {
			fmt.Println(err)
			continue
		}
		t, err := jwt.Parse(s, func(*jwt.Token) (any, error) { return k.public, nil }, clock)
		fmt.Println(strings.Count(s, "."), t.Valid, t.Method.Alg(), err)
	}
}
