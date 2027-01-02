package main

import (
	"bytes"
	"crypto/aes"
	"crypto/cipher"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/hmac"
	"crypto/rand"
	"crypto/sha256"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"net"
	"os"
	"path/filepath"
	"time"
)

func main() {
	// UDP over loopback.
	pc, err := net.ListenPacket("udp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	c, _ := net.Dial("udp", pc.LocalAddr().String())
	c.Write([]byte("ping"))
	buf := make([]byte, 16)
	pc.SetReadDeadline(time.Now().Add(time.Second))
	n, from, err := pc.ReadFrom(buf)
	fmt.Println(string(buf[:n]), from != nil, err)
	c.Close()
	pc.Close()

	// A Unix socket.
	dir, _ := os.MkdirTemp("", "u")
	defer os.RemoveAll(dir)
	sock := filepath.Join(dir, "s")
	ul, err := net.Listen("unix", sock)
	if err != nil {
		panic(err)
	}
	go func() {
		conn, _ := ul.Accept()
		conn.Write([]byte("over unix"))
		conn.Close()
	}()
	uc, _ := net.Dial("unix", sock)
	m, _ := uc.Read(buf)
	fmt.Println(string(buf[:m]))
	uc.Close()
	ul.Close()

	mac := hmac.New(sha256.New, []byte("key"))
	mac.Write([]byte("msg"))
	fmt.Println(hex.EncodeToString(mac.Sum(nil))[:16])
	block, _ := aes.NewCipher(bytes.Repeat([]byte{1}, 32))
	gcm, _ := cipher.NewGCM(block)
	nonce := make([]byte, gcm.NonceSize())
	sealed := gcm.Seal(nil, nonce, []byte("secret"), nil)
	opened, err := gcm.Open(nil, nonce, sealed, nil)
	fmt.Println(base64.StdEncoding.EncodeToString(sealed)[:8], string(opened), err)
	key, _ := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
	h := sha256.Sum256([]byte("doc"))
	sig, _ := ecdsa.SignASN1(rand.Reader, key, h[:])
	fmt.Println(ecdsa.VerifyASN1(&key.PublicKey, h[:], sig))
	b := make([]byte, 8)
	binary.BigEndian.PutUint32(b, 0xdeadbeef)
	fmt.Println(hex.EncodeToString(b), binary.LittleEndian.Uint16(b))
}
