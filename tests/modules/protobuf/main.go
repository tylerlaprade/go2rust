package main

import (
	"fmt"
	"slices"
	"strings"

	"google.golang.org/protobuf/encoding/protojson"
	"google.golang.org/protobuf/encoding/prototext"
	"google.golang.org/protobuf/encoding/protowire"
	"google.golang.org/protobuf/proto"
	"google.golang.org/protobuf/reflect/protodesc"
	"google.golang.org/protobuf/reflect/protoreflect"
	"google.golang.org/protobuf/reflect/protoregistry"
	"google.golang.org/protobuf/types/descriptorpb"
	"google.golang.org/protobuf/types/dynamicpb"
	"google.golang.org/protobuf/types/known/anypb"
	"google.golang.org/protobuf/types/known/durationpb"
	"google.golang.org/protobuf/types/known/fieldmaskpb"
	"google.golang.org/protobuf/types/known/structpb"
	"google.golang.org/protobuf/types/known/timestamppb"
	"google.golang.org/protobuf/types/known/wrapperspb"
)

func main() {
	s, err := structpb.NewStruct(map[string]any{"name": "a", "n": 1.5, "list": []any{true, nil, "x"}, "in": map[string]any{"k": "v"}})
	if err != nil {
		panic(err)
	}
	b, err := proto.MarshalOptions{Deterministic: true}.Marshal(s)
	fmt.Printf("%x %v\n", b, err)
	var back structpb.Struct
	fmt.Println(proto.Unmarshal(b, &back), proto.Equal(s, &back), back.AsMap())
	fmt.Println(proto.Unmarshal(b[:len(b)-1], &back) != nil)
	squeeze := func(b []byte, err error) string {
		return strings.ReplaceAll(string(b), " ", "") + fmt.Sprint(" ", err)
	}
	fmt.Println(squeeze(protojson.Marshal(s)))
	any1, _ := anypb.New(durationpb.New(90e9))
	fmt.Println(squeeze(protojson.Marshal(any1)), any1.MessageIs(&durationpb.Duration{}))
	fmt.Println(squeeze(prototext.MarshalOptions{Multiline: false}.Marshal(any1)))
	var t timestamppb.Timestamp
	fmt.Println(protojson.Unmarshal([]byte(`"2026-01-02T03:04:05.5Z"`), &t), t.Seconds, t.Nanos, t.IsValid())
	err = protojson.Unmarshal([]byte(`"not a time"`), &t)
	fmt.Println(strings.Contains(err.Error(), "invalid google.protobuf.Timestamp"))
	mask, err := fieldmaskpb.New(&descriptorpb.FileDescriptorProto{}, "name", "message_type")
	fmt.Println(mask.GetPaths(), err)
	fmt.Println(wrapperspb.String("x").GetValue(), proto.Size(wrapperspb.Int64(-1)))

	file := &descriptorpb.FileDescriptorProto{}
	err = prototext.Unmarshal([]byte(`
		name: "shop.proto" package: "shop" syntax: "proto3"
		message_type { name: "Item"
			field { name: "id" number: 1 type: TYPE_INT32 label: LABEL_OPTIONAL json_name: "id" }
			field { name: "tags" number: 2 type: TYPE_STRING label: LABEL_REPEATED json_name: "tags" }
			field { name: "part" number: 3 type: TYPE_MESSAGE type_name: ".shop.Item" label: LABEL_OPTIONAL json_name: "part" }
			field { name: "kind" number: 4 type: TYPE_ENUM type_name: ".shop.Kind" label: LABEL_OPTIONAL json_name: "kind" }
		}
		enum_type { name: "Kind" value { name: "NONE" number: 0 } value { name: "BIG" number: 1 } }`), file)
	if err != nil {
		panic(err)
	}
	fd, err := protodesc.NewFile(file, protoregistry.GlobalFiles)
	if err != nil {
		panic(err)
	}
	item := fd.Messages().ByName("Item")
	m := dynamicpb.NewMessage(item)
	fmt.Println(protojson.Unmarshal([]byte(`{"id":7,"tags":["a","b"],"part":{"id":8},"kind":"BIG"}`), m))
	b, _ = proto.MarshalOptions{Deterministic: true}.Marshal(m)
	fmt.Printf("%x\n", b)
	var set []string
	m.Range(func(f protoreflect.FieldDescriptor, v protoreflect.Value) bool {
		set = append(set, fmt.Sprint(f.FullName(), f.Cardinality(), f.Kind(), v.IsValid()))
		return true
	})
	slices.Sort(set)
	fmt.Println(set)
	clone := proto.Clone(m)
	clone.ProtoReflect().Clear(item.Fields().ByName("part"))
	fmt.Println(proto.Equal(m, clone), clone.ProtoReflect().Has(item.Fields().ByName("part")))
	proto.Merge(clone, m)
	fmt.Println(clone.ProtoReflect().Get(item.Fields().ByName("tags")).List().Len())
	for len(b) > 0 {
		n, t, l := protowire.ConsumeField(b)
		fmt.Println(n, t, l)
		b = b[l:]
	}
	_, err = protoregistry.GlobalTypes.FindMessageByName("no.Such")
	fmt.Println(err == protoregistry.NotFound)
}
