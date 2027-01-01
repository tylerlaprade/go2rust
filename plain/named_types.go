package plain

import (
	"go/types"
	"iter"
)

func namedTypes(t types.Type) iter.Seq[*types.Named] {
	return func(yield func(*types.Named) bool) { eachNamed(t, yield) }
}

func eachNamed(t types.Type, yield func(*types.Named) bool) bool {
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		return yield(t)
	case *types.Pointer:
		return eachNamed(t.Elem(), yield)
	case *types.Slice:
		return eachNamed(t.Elem(), yield)
	case *types.Array:
		return eachNamed(t.Elem(), yield)
	case *types.Map:
		return eachNamed(t.Key(), yield) && eachNamed(t.Elem(), yield)
	case *types.Signature:
		return eachNamed(t.Params(), yield) && eachNamed(t.Results(), yield)
	case *types.Tuple:
		for v := range t.Variables() {
			if !eachNamed(v.Type(), yield) {
				return false
			}
		}
	}
	return true
}

func pointsTo(t types.Type) types.Type {
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		return p.Elem()
	}
	return t
}

func searchTypes(root types.Type, check func(types.Type, func(types.Type) bool) bool) bool {
	seen := map[types.Type]bool{}
	var visit func(types.Type) bool
	visit = func(t types.Type) bool {
		t = types.Unalias(t)
		if seen[t] {
			return false
		}
		seen[t] = true
		return check(t, visit)
	}
	return visit(root)
}
