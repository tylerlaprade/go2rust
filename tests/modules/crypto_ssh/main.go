package main

import (
	"bytes"
	"crypto/ed25519"
	"errors"
	"fmt"
	"io"
	"net"
	"strings"

	"golang.org/x/crypto/argon2"
	"golang.org/x/crypto/bcrypt"
	"golang.org/x/crypto/blake2b"
	"golang.org/x/crypto/chacha20poly1305"
	"golang.org/x/crypto/nacl/secretbox"
	"golang.org/x/crypto/scrypt"
	"golang.org/x/crypto/ssh"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func signer(seed byte) ssh.Signer {
	s, err := ssh.NewSignerFromKey(ed25519.NewKeyFromSeed(bytes.Repeat([]byte{seed}, 32)))
	check(err)
	return s
}

func serve(c net.Conn) {
	config := &ssh.ServerConfig{PasswordCallback: func(m ssh.ConnMetadata, password []byte) (*ssh.Permissions, error) {
		if m.User() == "gopher" && string(password) == "right" {
			return nil, nil
		}
		return nil, errors.New("denied")
	}}
	config.AddHostKey(signer(1))
	_, chans, reqs, err := ssh.NewServerConn(c, config)
	if err != nil {
		c.Close()
		return
	}
	go ssh.DiscardRequests(reqs)
	for ch := range chans {
		if ch.ChannelType() != "session" {
			ch.Reject(ssh.UnknownChannelType, "only sessions")
			continue
		}
		session, requests, err := ch.Accept()
		check(err)
		go func() {
			for r := range requests {
				if r.Type != "exec" {
					r.Reply(false, nil)
					continue
				}
				r.Reply(true, nil)
				var command struct{ Text string }
				check(ssh.Unmarshal(r.Payload, &command))
				in, _ := io.ReadAll(session)
				fmt.Fprintf(session, "ran %s on %d bytes", command.Text, len(in))
				status := struct{ Status uint32 }{0}
				if strings.HasPrefix(command.Text, "fail") {
					status.Status = 3
				}
				session.SendRequest("exit-status", false, ssh.Marshal(status))
				session.Close()
			}
		}()
	}
}

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	check(err)
	go func() {
		for {
			c, err := l.Accept()
			if err != nil {
				return
			}
			go serve(c)
		}
	}()
	dial := func(password string, host ssh.Signer) (*ssh.Client, error) {
		return ssh.Dial("tcp", l.Addr().String(), &ssh.ClientConfig{User: "gopher", Auth: []ssh.AuthMethod{ssh.Password(password)}, HostKeyCallback: ssh.FixedHostKey(host.PublicKey())})
	}
	_, err = dial("wrong", signer(1))
	fmt.Println(err)
	_, err = dial("right", signer(2))
	fmt.Println(err)
	client, err := dial("right", signer(1))
	check(err)
	for _, command := range []string{"ls", "fail now"} {
		s, err := client.NewSession()
		check(err)
		s.Stdin = strings.NewReader(strings.Repeat("data", 50000))
		out, err := s.Output(command)
		var exit *ssh.ExitError
		fmt.Printf("%s %v %v\n", out, err, errors.As(err, &exit))
	}
	_, _, err = client.OpenChannel("other", nil)
	fmt.Println(err, client.Close(), string(client.ServerVersion()))
	fmt.Print(ssh.FingerprintSHA256(signer(1).PublicKey()), " ", string(ssh.MarshalAuthorizedKey(signer(1).PublicKey())))

	hash, err := bcrypt.GenerateFromPassword([]byte("secret"), bcrypt.MinCost)
	check(err)
	fmt.Println(bcrypt.CompareHashAndPassword(hash, []byte("secret")), bcrypt.CompareHashAndPassword(hash, []byte("other")))
	fmt.Printf("%x\n", argon2.IDKey([]byte("secret"), []byte("saltsalt"), 1, 1024, 2, 32))
	key, err := scrypt.Key([]byte("secret"), []byte("salt"), 1024, 8, 1, 32)
	fmt.Printf("%x %v\n", key, err)
	fmt.Printf("%x\n", blake2b.Sum256([]byte("text")))
	aead, err := chacha20poly1305.NewX(key)
	check(err)
	sealed := aead.Seal(nil, make([]byte, 24), bytes.Repeat([]byte("message "), 30), []byte("extra"))
	fmt.Printf("%x\n", sealed)
	sealed[3] ^= 1
	_, err = aead.Open(nil, make([]byte, 24), sealed, []byte("extra"))
	fmt.Println(err)
	box := secretbox.Seal(nil, []byte("boxed"), &[24]byte{1}, (*[32]byte)(key))
	open, ok := secretbox.Open(nil, box, &[24]byte{1}, (*[32]byte)(key))
	fmt.Printf("%x %s %v\n", box, open, ok)
}
