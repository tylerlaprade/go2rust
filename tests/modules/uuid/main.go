package main

import (
	"bytes"
	"encoding/json"
	"fmt"

	"github.com/google/uuid"
)

func main() {
	u := uuid.MustParse("6ba7b810-9dad-11d1-80b4-00c04fd430c8")
	fmt.Println(u, u.Version(), u.Variant(), u.URN(), u.ID(), u.Domain(), u.ClockSequence(), u == uuid.NameSpaceDNS)
	fmt.Printf("%x\n", u.NodeID())
	s, n := u.Time().UnixTime()
	fmt.Println(s, n)
	fmt.Println(uuid.NewSHA1(uuid.NameSpaceURL, []byte("https://a.example")), uuid.NewMD5(uuid.NameSpaceDNS, []byte("a.example")))
	for _, s := range []string{"urn:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8", "{6ba7b810-9dad-11d1-80b4-00c04fd430c8}", "6ba7b8109dad11d180b400c04fd430c8", "6BA7B810-9DAD-11D1-80B4-00C04FD430C8", "6ba7b810-9dad-11d1-80b4-00c04fd430cg", "short", "xxx:uuid:6ba7b810-9dad-11d1-80b4-00c04fd430c8"} {
		u, err := uuid.Parse(s)
		fmt.Println(u, err, uuid.Validate(s), uuid.IsInvalidLengthError(err))
	}
	uuid.SetRand(bytes.NewReader(bytes.Repeat([]byte{0xab, 0xcd, 0x12, 0x34}, 8)))
	fmt.Println(uuid.New(), uuid.New())
	_, err := uuid.NewRandom()
	fmt.Println(err)
	uuid.SetRand(nil)
	seen := map[uuid.UUID]bool{}
	for range 1000 {
		seen[uuid.New()] = true
	}
	seven := uuid.Must(uuid.NewV7())
	one := uuid.Must(uuid.NewUUID())
	fmt.Println(len(seen), seven.Version(), one.Version(), uuid.Must(uuid.NewV7()).String() > seven.String())
	j, err := json.Marshal(map[uuid.UUID]any{u: []uuid.UUID{uuid.Nil, uuid.Max}, uuid.Nil: uuid.NullUUID{}})
	fmt.Println(string(j), err)
	var back struct{ ID uuid.NullUUID }
	fmt.Println(json.Unmarshal([]byte(`{"ID":"6ba7b810-9dad-11d1-80b4-00c04fd430c8"}`), &back), back)
	fmt.Println(json.Unmarshal([]byte(`{"ID":"x"}`), &back))
	fmt.Println(back.ID.UUID.Scan(3), back.ID.UUID.Scan([]byte("6ba7b8109dad11d1")), back.ID.UUID.Scan(""))
}
