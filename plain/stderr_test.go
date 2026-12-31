package plain

import (
	"strings"
	"testing"
)

func TestPrintsToStandardError(t *testing.T) {
	for code, want := range map[string]string{
		`fmt.Fprintln(os.Stderr,"a",n)`:              `eprintln!("a {n}");`,
		`fmt.Fprintln(os.Stderr)`:                    `eprintln!();`,
		`fmt.Fprintf(os.Stderr,"%d%%\n",n)`:          `eprintln!("{n}%");`,
		`fmt.Fprintf(os.Stderr,"\n")`:                `eprintln!();`,
		`fmt.Fprintf(os.Stderr,"%d:",n)`:             `eprint!("{n}:");`,
		`fmt.Fprint(os.Stderr,"a","b\n")`:            `eprint!("ab\n");`,
		`fmt.Print("a? ");fmt.Fprintln(os.Stderr,n)`: `io::stdout().flush().unwrap();`,
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\";\"os\")\nfunc main(){n:=2;_=n;"+code+"}"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", code, out.Refusals)
		} else if text := rendered(out); !strings.Contains(text, want) {
			t.Errorf("%s: missing %s: %s", code, want, text)
		}
	}
	for _, code := range []string{
		`n,_:=fmt.Fprintln(os.Stderr,"a");_=n`,
		`os.Stderr=os.Stdout;fmt.Fprintln(os.Stderr,"a")`,
		`f:=os.Stderr;fmt.Fprintln(f,"a")`,
		`fmt.Fprintln(os.Stdin,"a")`,
		`fmt.Fprintln(os.Stderr,os.Stderr)`,
		`fmt.Fprintf(os.Stderr,"%x\n",10)`,
		`fmt.Fprint(os.Stderr,1)`,
	} {
		if len(Check(checked(t, "package main\nimport (\"fmt\";\"os\")\nfunc main(){"+code+"}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}
