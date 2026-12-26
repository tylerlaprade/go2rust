package main

import (
	"context"
	"errors"
	"net"
	"os"
	"time"

	"github.com/rs/zerolog"
)

type user struct {
	Name string `json:"name"`
	Age  int    `json:"age"`
}

func (u user) MarshalZerologObject(e *zerolog.Event) { e.Str("n", u.Name).Int("a", u.Age) }

func main() {
	at := time.Date(2026, 1, 2, 3, 4, 5, 6000000, time.UTC)
	zerolog.TimestampFunc = func() time.Time { return at }
	log := zerolog.New(os.Stdout).With().Timestamp().Str("app", "test").Logger()
	log.Info().Str("quoted", "a\"b\n\x01é").Int("n", -3).Float64("f", 1e21).Bool("ok", true).Dur("took", 1500*time.Millisecond).Msg("started")
	log.Error().Err(errors.New("broken")).Strs("list", []string{"a", "b"}).Bytes("raw", []byte{0xff, 'x'}).Hex("hex", []byte{1, 2}).Msgf("failed %d", 2)
	log.Warn().Object("user", user{"Ann", 30}).Interface("same", user{"Bob", 31}).IPAddr("ip", net.IPv4(1, 2, 3, 4)).Dict("d", zerolog.Dict().Uint8("x", 1)).Send()
	log.Info().Array("mixed", zerolog.Arr().Int(1).Str("two").Object(user{"C", 3})).Time("t", at).TimeDiff("diff", at.Add(time.Second), at).Msg("")
	quiet := log.Level(zerolog.WarnLevel)
	quiet.Info().Msg("hidden")
	quiet.WithLevel(zerolog.NoLevel).Msg("no level")
	sampled := log.Sample(&zerolog.BasicSampler{N: 3})
	for i := range 7 {
		sampled.Info().Int("i", i).Msg("sampled")
	}
	hooked := log.Hook(zerolog.HookFunc(func(e *zerolog.Event, l zerolog.Level, m string) { e.Int("length", len(m)) }))
	hooked.Info().Caller().Msg("hooked")
	ctx := log.WithContext(context.Background())
	zerolog.Ctx(ctx).Info().Fields(map[string]any{"b": 2, "a": 1.5}).Msg("from context")
	console := zerolog.New(zerolog.ConsoleWriter{Out: os.Stdout, NoColor: true, TimeFormat: time.RFC3339}).With().Timestamp().Logger()
	console.Info().Str("k", "v w").Int("n", 1).Msg("pretty")
	console.Error().Err(errors.New("bad")).Msg("pretty")
	colored := zerolog.New(zerolog.ConsoleWriter{Out: os.Stdout, PartsExclude: []string{"time"}})
	colored.Warn().Str("k", "v").Msg("colored")
	defer func() { println(recover().(string)) }()
	log.Panic().Msg("stop")
}
