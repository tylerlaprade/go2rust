package plain

import (
	"flag"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strconv"
	"strings"
	"time"

	"go2rust/rules"
)

type durationFlag struct {
	register, parse ast.Stmt
	value           *types.Var
	name, usage     string
	initial         int64
}

func (j *judge) planFlag() {
	if j.Name != "main" || !slices.ContainsFunc(j.Types.Imports(), func(pkg *types.Package) bool { return pkg.Path() == "flag" }) {
		return
	}
	for _, file := range j.Syntax {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Body == nil || fn.Recv != nil || fn.Name.Name != "main" {
				continue
			}
			for i, stmt := range fn.Body.List {
				parse, ok := stmt.(*ast.ExprStmt)
				if i > 0 && ok && j.functionName(parse.X) == "flag.Parse" {
					j.durationOption(fn.Body.List[i-1], parse)
					return
				}
			}
		}
	}
}

func (j *judge) durationOption(register ast.Stmt, parse *ast.ExprStmt) {
	var id *ast.Ident
	var init ast.Expr
	switch s := register.(type) {
	case *ast.AssignStmt:
		if s.Tok != token.DEFINE || len(s.Lhs) != 1 {
			return
		}
		id, init = s.Lhs[0].(*ast.Ident), s.Rhs[0]
	case *ast.DeclStmt:
		d := s.Decl.(*ast.GenDecl)
		if d.Tok != token.VAR || len(d.Specs) != 1 {
			return
		}
		v := d.Specs[0].(*ast.ValueSpec)
		if len(v.Names) != 1 || len(v.Values) != 1 || v.Type != nil {
			return
		}
		id, init = v.Names[0], v.Values[0]
	default:
		return
	}
	if id.Name == "_" || j.functionName(init) != "flag.Duration" {
		return
	}
	call := init.(*ast.CallExpr)
	for _, arg := range call.Args {
		if j.TypesInfo.Types[arg].Value == nil {
			return
		}
	}
	name := constant.StringVal(j.TypesInfo.Types[call.Args[0]].Value)
	if name == "" || strings.HasPrefix(name, "-") || strings.Contains(name, "=") {
		return
	}
	initial, _ := constant.Int64Val(j.TypesInfo.Types[call.Args[1]].Value)
	help := constant.StringVal(j.TypesInfo.Types[call.Args[2]].Value)
	value := j.TypesInfo.Defs[id].(*types.Var)
	var reads []*ast.StarExpr
	main := j.Types.Scope().Lookup("main")
	for use, obj := range j.TypesInfo.Uses {
		if obj == main {
			return
		}
		if obj != value {
			continue
		}
		star, ok := j.parents[use].(*ast.StarExpr)
		if !ok {
			return
		}
		parent := j.parents[star]
		if slices.Contains(j.writes(parent), ast.Expr(star)) {
			return
		}
		if u, ok := parent.(*ast.UnaryExpr); ok && u.Op == token.AND {
			return
		}
		if loop, ok := parent.(*ast.RangeStmt); ok && loop.X != star {
			return
		}
		reads = append(reads, star)
	}
	var usage strings.Builder
	set := flag.NewFlagSet("", flag.ContinueOnError)
	set.SetOutput(&usage)
	set.Duration(name, time.Duration(initial), help)
	set.PrintDefaults()
	j.flag = &durationFlag{register, parse, value, name, usage.String(), initial}
	j.handles[id] = true
	for _, c := range []*ast.CallExpr{call, parse.X.(*ast.CallExpr)} {
		j.handles[c] = true
		if sel, ok := c.Fun.(*ast.SelectorExpr); ok {
			j.handles[sel.Sel] = true
		}
	}
	for _, read := range reads {
		j.handles[read], j.handles[read.X] = true, true
	}
}

func (e *writer) parseDurationFlag() string {
	f := e.flag
	e.helpers["duration_flag"] = durationFlagRust
	return "let " + e.name(f.value) + " = duration_flag(" + rules.TextLiteral(f.name) + ", " + strconv.FormatInt(f.initial, 10) + ", " + rules.TextLiteral(f.usage) + ");\n"
}

const durationFlagRust = `
pub(super) fn duration_flag(name: &str, mut delay: i64, usage: &str) -> i64 {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_default();
    let quit = |message: &str, status| -> ! {
        eprint!("{message}Usage of {program}:\n{usage}");
        std::process::exit(status)
    };
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') || arg == "-" || arg == "--" { break; }
        let mut parts = arg.strip_prefix("--").unwrap_or(&arg[1..]).splitn(2, '=');
        match parts.next() {
            Some(key) if key == name => (),
            Some("h" | "help") => quit("", 0),
            _ => quit(&format!("unknown flag: {arg}\n"), 2),
        }
        let value = parts.next().map(str::to_owned).or_else(|| args.next());
        delay = match value.as_deref().and_then(parse_duration) {
            Some(nanos) => nanos,
            None => quit(&format!("expected a duration for -{name}\n"), 2),
        };
    }
    delay
}

fn parse_duration(mut text: &str) -> Option<i64> {
    if text == "0" { return Some(0); }
    let mut total = 0i64;
    loop {
        let (number, rest) = text.split_at(text.find(|c: char| !c.is_ascii_digit() && c != '.')?);
        let end = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
        let scale = match &rest[..end] {
            "ns" => 1, "us" | "µs" | "μs" => 1_000, "ms" => 1_000_000,
            "s" => 1_000_000_000, "m" => 60_000_000_000, "h" => 3_600_000_000_000,
            _ => return None,
        };
        let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
        total = total.checked_add(whole.parse::<i64>().ok()?.checked_mul(scale)?)?;
        if !fraction.is_empty() {
            let divisor = 10i64.checked_pow(fraction.len().try_into().ok()?)?;
            let part = fraction.parse::<i64>().ok()? as f64 * (scale as f64 / divisor as f64);
            total = total.checked_add(part as i64)?;
        }
        text = &rest[end..];
        if text.is_empty() { return Some(total); }
    }
}
`
