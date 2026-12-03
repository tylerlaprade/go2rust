package main

import (
	"go/types"
	"sort"
)

// fmt calls no String or Error method on a value it reached through an
// unexported struct field, nor on anything inside that value: reflection
// can't turn such a value back into an interface (#388). A struct's
// Display prints such a field with go_format_hidden's flag set, and the
// Display of each of the package's types with one of those methods that a
// field like that can reach prints the type's plain value while the flag
// is set.

var hiddenMethodTypeNamesCache = map[*types.Info]map[string]bool{}

// hiddenMethodTypeNames names the types of the package being translated
// whose Display calls a String or Error method and whose values an
// unexported field of one of the package's structs holds, directly or
// inside a struct, a slice, an array or a map it holds.
func hiddenMethodTypeNames() map[string]bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || typeInfo.pkg == nil {
		return nil
	}
	if names, ok := hiddenMethodTypeNamesCache[typeInfo.info]; ok {
		return names
	}
	names := map[string]bool{}
	var structs []*types.Struct
	for _, obj := range typeInfo.info.Defs {
		typeName, ok := obj.(*types.TypeName)
		if !ok || typeName.Pkg() != typeInfo.pkg || typeName.IsAlias() {
			continue
		}
		if st, ok := typeName.Type().Underlying().(*types.Struct); ok {
			structs = append(structs, st)
		}
	}
	for _, st := range structs {
		for i := 0; i < st.NumFields(); i++ {
			field := st.Field(i)
			if field.Exported() {
				continue
			}
			for _, named := range hiddenMethodTypesReachedFrom(field.Type()) {
				names[named.Obj().Name()] = true
			}
		}
	}
	hiddenMethodTypeNamesCache[typeInfo.info] = names
	return names
}

// hiddenMethodTypesReachedFrom lists, sorted by name, the package's types
// with a String or Error method that fmt reaches from a value of type typ
// without going through a pointer, an interface, a channel or a function:
// typ itself, the fields of a struct, the elements of a slice or an array,
// and the keys and values of a map.
func hiddenMethodTypesReachedFrom(typ types.Type) []*types.Named {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return nil
	}
	seen := map[types.Type]bool{}
	var found []*types.Named
	var walk func(types.Type)
	walk = func(t types.Type) {
		t = types.Unalias(t)
		if t == nil || seen[t] {
			return
		}
		seen[t] = true
		switch u := t.(type) {
		case *types.Named:
			if u.Obj() != nil && u.Obj().Pkg() == typeInfo.pkg && u.TypeArgs().Len() == 0 && namedTypeDisplayCallsMethod(u) {
				found = append(found, u)
			}
			walk(u.Underlying())
		case *types.Struct:
			for i := 0; i < u.NumFields(); i++ {
				walk(u.Field(i).Type())
			}
		case *types.Slice:
			walk(u.Elem())
		case *types.Array:
			walk(u.Elem())
		case *types.Map:
			walk(u.Key())
			walk(u.Elem())
		}
	}
	walk(typ)
	sort.Slice(found, func(i, j int) bool { return found[i].Obj().Name() < found[j].Obj().Name() })
	return found
}

// namedTypeDisplayCallsMethod reports whether the Display of named calls its
// String or Error method: a String with a value receiver, or an Error.
func namedTypeDisplayCallsMethod(named *types.Named) bool {
	return typeHasGoStringMethod(named) || typeHasGoErrorMethod(named)
}

// structFieldPrintsHidden reports whether a struct's Display prints the
// field with go_format_hidden's flag set: the field is unexported and holds
// a value of a type whose Display would call a method.
func structFieldPrintsHidden(exported bool, fieldType types.Type) bool {
	return !exported && fieldType != nil && len(hiddenMethodTypesReachedFrom(fieldType)) > 0
}

// typeDisplayKnowsHidden reports whether the Display of the type the
// package declares as typeName prints its plain value while
// go_format_hidden's flag is set.
func typeDisplayKnowsHidden(typeName string) bool {
	return hiddenMethodTypeNames()[typeName]
}
