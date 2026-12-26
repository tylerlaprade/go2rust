package main

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"

	"github.com/spf13/pflag"
	"github.com/spf13/viper"
)

type config struct {
	Server struct {
		Host    string
		Port    int
		Timeout time.Duration
	}
	Tags  []string
	Users map[string]int `mapstructure:"users"`
}

func main() {
	files := map[string]string{
		"yaml": "server:\n  host: a.example\n  port: 80\n  timeout: 1m30s\ntags: [x, y]\nusers:\n  Ann: 3\n",
		"json": `{"server":{"host":"b.example","port":81,"timeout":"2s"},"tags":["z"],"users":{"bob":4}}`,
		"toml": "tags = ['t']\n[server]\nhost = 'c.example'\nport = 82\ntimeout = '3h'\n[users]\ncy = 5\n",
	}
	for _, kind := range []string{"yaml", "json", "toml"} {
		v := viper.New()
		v.SetConfigType(kind)
		fmt.Println(v.ReadConfig(strings.NewReader(files[kind])))
		var c config
		fmt.Printf("%v %+v\n", v.Unmarshal(&c), c)
		fmt.Println(v.GetString("SERVER.Host"), v.GetDuration("server.timeout"), v.GetStringSlice("tags"), v.IsSet("server.none"), v.Get("users"))
	}
	dir, err := os.MkdirTemp("", "viper")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir)
	os.WriteFile(filepath.Join(dir, "app.yaml"), []byte(files["yaml"]), 0o600)
	v := viper.New()
	v.SetConfigName("app")
	v.AddConfigPath(dir)
	v.SetDefault("server.port", 1)
	v.SetDefault("level", "info")
	fmt.Println(v.ReadInConfig(), filepath.Base(v.ConfigFileUsed()))
	os.Setenv("APP_SERVER_HOST", "from.env")
	v.SetEnvPrefix("app")
	v.SetEnvKeyReplacer(strings.NewReplacer(".", "_"))
	v.AutomaticEnv()
	flags := pflag.NewFlagSet("app", pflag.ContinueOnError)
	flags.IntP("port", "p", 9, "the port")
	flags.Bool("verbose", false, "say more")
	v.BindPFlag("server.port", flags.Lookup("port"))
	fmt.Println(v.GetInt("server.port"), v.GetString("server.host"), v.GetString("level"))
	fmt.Println(flags.Parse([]string{"-p", "7", "--verbose", "rest"}), flags.Args(), v.GetInt("server.port"))
	fmt.Print(flags.FlagUsages())
	fmt.Println(flags.Parse([]string{"--nope"}))
	v.Set("server.host", "set")
	v.MergeConfigMap(map[string]any{"extra": map[string]any{"deep": 1}})
	fmt.Println(v.AllSettings(), v.Sub("extra").GetInt("deep"))
	var out bytes.Buffer
	fmt.Println(v.WriteConfigTo(&out))
	fmt.Print(out.String())
	none := viper.New()
	none.SetConfigName("missing")
	_, missing := none.ReadInConfig().(viper.ConfigFileNotFoundError)
	fmt.Println(missing)
	bad := viper.New()
	bad.SetConfigType("yaml")
	fmt.Println(bad.ReadConfig(strings.NewReader("a: [")))
}
