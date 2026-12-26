package main

import (
	"fmt"
	"io"
	"strings"

	"golang.org/x/text/cases"
	"golang.org/x/text/collate"
	"golang.org/x/text/currency"
	"golang.org/x/text/encoding/charmap"
	"golang.org/x/text/encoding/japanese"
	"golang.org/x/text/encoding/unicode"
	"golang.org/x/text/feature/plural"
	"golang.org/x/text/language"
	"golang.org/x/text/language/display"
	"golang.org/x/text/message"
	"golang.org/x/text/number"
	"golang.org/x/text/transform"
	"golang.org/x/text/unicode/norm"
	"golang.org/x/text/width"
)

func main() {
	message.Set(language.English, "%d files", plural.Selectf(1, "%d", "=0", "no files", "one", "one file", "other", "%[1]d files"))
	message.SetString(language.German, "hello %s", "hallo %s")
	for _, tag := range []language.Tag{language.English, language.German, language.Hindi, language.French} {
		p := message.NewPrinter(tag)
		p.Println(1234567.891, number.Percent(0.256), number.Decimal(-9876543), number.Scientific(12345.678))
		p.Printf("hello %s\n", "you")
		p.Println(currency.Symbol(currency.EUR.Amount(1234.5)))
	}
	p := message.NewPrinter(language.English)
	for n := range 3 {
		p.Printf("%d files", n)
		fmt.Println()
	}
	words := []string{"zebra", "Äpfel", "apfel", "ähnlich", "Zoo", "öl", "ol"}
	collate.New(language.German).SortStrings(words)
	fmt.Println(words)
	collate.New(language.Swedish).SortStrings(words)
	fmt.Println(words)
	fmt.Println(cases.Title(language.English).String("the QUICK o'brien"), cases.Upper(language.Turkish).String("izmir"), cases.Lower(language.Greek).String("ΟΔΟΣ"))
	m := language.NewMatcher([]language.Tag{language.English, language.BrazilianPortuguese, language.MustParse("zh-Hant")})
	for _, want := range []string{"pt", "zh-TW", "fr;q=0.8, en-GB", "nonsense-tag-that-is-too-long"} {
		tag, i := language.MatchStrings(m, want)
		fmt.Println(tag, i)
	}
	_, err := language.Parse("en-Latn-XX-!")
	fmt.Println(err)
	fmt.Println(display.Languages(language.French).Name(language.Japanese), display.Self.Name(language.Korean))
	fmt.Printf("%+q %+q %v\n", norm.NFD.String("é한"), norm.NFKC.String("ﬁ①e\u0301"), norm.NFC.IsNormalString("e\u0301"))
	b, err := charmap.Windows1252.NewEncoder().String("naïve €")
	fmt.Printf("%x %v\n", b, err)
	_, err = charmap.ISO8859_1.NewEncoder().String("€")
	fmt.Println(err)
	sjis, _ := japanese.ShiftJIS.NewEncoder().String("日本")
	back, _ := io.ReadAll(transform.NewReader(strings.NewReader(sjis), japanese.ShiftJIS.NewDecoder()))
	fmt.Printf("%x %s\n", sjis, back)
	u16, _ := unicode.UTF16(unicode.LittleEndian, unicode.UseBOM).NewEncoder().String("a😀")
	fmt.Printf("%x %s\n", u16, width.Narrow.String("ＡＢＣ１"))
}
