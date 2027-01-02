package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

func network(t types.Type) bool {
	p, ok := types.Unalias(t).(*types.Pointer)
	if !ok {
		return false
	}
	n, ok := types.Unalias(p.Elem()).(*types.Named)
	return ok && n.Obj().Pkg() != nil && n.Obj().Pkg().Path() == "net" && n.Obj().Name() == "IPNet"
}

func networkList(t types.Type) bool {
	list := borrowedList(t)
	return list != nil && network(list.Elem())
}

func (j *judge) parseNetwork(c *ast.CallExpr) {
	set, b := j.checkedFirst(c)
	if set == nil || b.used {
		j.no(c, "the network must be checked immediately without using the address or error")
		return
	}
	j.reads[set] = b
	j.handles[set.Lhs[0]] = true
}

func (j *judge) networkMethod(c *ast.CallExpr) {
	sel, ok := c.Fun.(*ast.SelectorExpr)
	if !ok {
		return
	}
	field := func(x ast.Expr, name string) bool {
		part, ok := x.(*ast.SelectorExpr)
		if !ok || part.Sel.Name != name || !network(j.TypesInfo.TypeOf(part.X)) || j.object(part.X) == nil {
			return false
		}
		j.handles[part], j.handles[part.Sel] = true, true
		return true
	}
	switch sel.Sel.Name {
	case "Contains":
		if !network(j.TypesInfo.TypeOf(sel.X)) || j.object(sel.X) == nil || len(c.Args) != 1 || !field(c.Args[0], "IP") {
			return
		}
	case "String":
		if len(c.Args) != 0 || !field(sel.X, "Mask") && (!network(j.TypesInfo.TypeOf(sel.X)) || j.object(sel.X) == nil) {
			return
		}
	default:
		return
	}
	j.handles[c], j.handles[sel], j.handles[sel.Sel] = true, true, true
}

func (j *judge) networkValue(id *ast.Ident) bool {
	v, ok := j.object(id).(*types.Var)
	if !ok || !network(v.Type()) {
		return false
	}
	if j.TypesInfo.Defs[id] != nil {
		switch p := j.parents[id].(type) {
		case *ast.Field:
			if v.Kind() == types.ParamVar {
				return true
			}
		case *ast.RangeStmt:
			if p.Value == id && p.Tok == token.DEFINE && networkList(j.TypesInfo.TypeOf(p.X)) {
				return true
			}
		case *ast.AssignStmt:
			if j.reads[p].value == v {
				return true
			}
		}
	} else {
		switch p := j.parents[id].(type) {
		case *ast.SelectorExpr:
			if j.handles[p] && p.X == id {
				return true
			}
		case *ast.CallExpr:
			if to := j.parameter(p, id); to != nil && to.Pkg() == j.Types && network(to.Type()) {
				return true
			}
			if j.builtin(p) == "append" && networkList(j.TypesInfo.TypeOf(p)) {
				for _, use := range j.reader.uses[v] {
					if other, ok := j.parents[use].(*ast.CallExpr); ok && use != id && j.builtin(other) == "append" {
						return false
					}
				}
				for at := ast.Node(p); at != nil; at = j.parents[at] {
					if block, ok := at.(*ast.BlockStmt); ok && block.Pos() < v.Pos() && v.Pos() < block.End() {
						return true
					}
					switch at.(type) {
					case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
						return false
					}
				}
			}
		}
	}
	return false
}

func (j *judge) checkNetworkArguments(c *ast.CallExpr) {
	for _, arg := range c.Args {
		if to := j.parameter(c, arg); to != nil && (network(to.Type()) || networkList(to.Type())) {
			if to.Pkg() != j.Types || j.object(arg) == nil || j.TypesInfo.Types[arg].IsNil() {
				j.no(arg, "a network passed to a function may be nil or shared")
			}
		}
	}
}

func (e *writer) parseCIDR(c *ast.CallExpr) string {
	e.helpers["network_parse"] = networkParse
	x := c.Args[0]
	if e.fileText(x) {
		return "std::str::from_utf8(" + e.asBytes(x, asReference) + ").ok().and_then(Network::parse)"
	}
	return "Network::parse(" + e.ref(x) + ")"
}

func (e *writer) networkCall(c *ast.CallExpr) string {
	sel := c.Fun.(*ast.SelectorExpr)
	if sel.Sel.Name == "Contains" {
		e.helpers["network_contains"] = networkContains
		return e.expr(sel.X).method("contains", e.expr(c.Args[0].(*ast.SelectorExpr).X).field("ip").code).code
	}
	if part, ok := sel.X.(*ast.SelectorExpr); ok {
		e.helpers["network_mask"] = networkMask
		return e.expr(part.X).method("mask_hex").code
	}
	e.helpers["network_display"] = networkDisplay
	return e.expr(sel.X).method("to_string").code
}

func (e *writer) finishNetwork() {
	if e.helpers["Network"] == "" && e.helpers["network_parse"] == "" {
		return
	}
	var methods string
	for _, name := range []string{"network_parse", "network_contains", "network_mask"} {
		methods += e.helpers[name]
		delete(e.helpers, name)
	}
	e.helpers["Network"] = networkType
	if methods != "" {
		e.helpers["Network"] += "\nimpl Network {" + methods + "}\n"
	}
	e.helpers["Network"] += e.helpers["network_display"]
	delete(e.helpers, "network_display")
}

const networkType = `
use std::net::IpAddr;

#[derive(Clone, Copy)]
pub(super) struct Network {
    pub(super) ip: IpAddr,
    mask: u128,
}
`

const networkParse = `
    pub(super) fn parse(cidr: &str) -> Option<Self> {
        let (address, prefix) = cidr.split_once('/')?;
        if !prefix.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let bits = prefix.parse::<u32>().ok()?;
        let ip = address.parse::<IpAddr>().ok()?;
        let width: u32 = if ip.is_ipv4() { 32 } else { 128 };
        let host = width.checked_sub(bits)?;
        let mask = u128::MAX.checked_shl(host).unwrap_or(0);
        let ip = match ip {
            IpAddr::V4(v4) => IpAddr::V4((v4.to_bits() & mask as u32).into()),
            IpAddr::V6(v6) => IpAddr::V6((v6.to_bits() & mask).into()),
        };
        Some(Self { ip, mask })
    }
`

const networkContains = `
    pub(super) fn contains(&self, ip: IpAddr) -> bool {
        match (self.ip.to_canonical(), ip.to_canonical()) {
            (IpAddr::V4(net), IpAddr::V4(addr)) => {
                net.to_bits() == addr.to_bits() & self.mask as u32
            }
            (IpAddr::V6(net), IpAddr::V6(addr)) => net.to_bits() == addr.to_bits() & self.mask,
            _ => false,
        }
    }
`

const networkMask = `
    pub(super) fn mask_hex(&self) -> String {
        match self.ip {
            IpAddr::V4(_) => format!("{:08x}", self.mask as u32),
            IpAddr::V6(_) => format!("{:032x}", self.mask),
        }
    }
`

const networkDisplay = `
impl std::fmt::Display for Network {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.ip.to_canonical() {
            IpAddr::V4(ip) => write!(f, "{ip}/{}", (self.mask as u32).count_ones()),
            IpAddr::V6(ip) => write!(f, "{ip}/{}", self.mask.count_ones()),
        }
    }
}
`
