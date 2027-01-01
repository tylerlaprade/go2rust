package plain

import (
	"go/types"
	"strings"
	"testing"
)

func TestErrorsThatStayOutOfABox(t *testing.T) {
	for name, test := range map[string]struct{ body, why string }{
		"compared by identity":      {`var odd=errors.New("odd");func f()error{return odd};func main(){if err:=f();err==odd{fmt.Println("odd")}}`, "errors are compared by identity"},
		"searched for":              {`var odd=errors.New("odd");func main(){if err:=check(1,"a");errors.Is(err,odd){fmt.Println("odd")}}`, "it uses errors.Is"},
		"a value read with it":      {`func main(){h,err:=half(1);if err!=nil{fmt.Println(h,err);return};fmt.Println(h)}`, "a value returned with an error is read"},
		"a value read after it":     {`func main(){h,err:=half(1);if err!=nil{fmt.Println(err)};fmt.Println(h)}`, "the value beside an error is read after a check that doesn't leave"},
		"a value without a check":   {`func main(){h,_:=half(1);fmt.Println(h)}`, "a value is read without checking the error beside it"},
		"a value worked out":        {`func f(n int)(int,error){return len(fmt.Sprint(n)),errors.New("no")};func main(){f(1)}`, "the value returned with an error is worked out"},
		"kept":                      {`func main(){var last error;if err:=check(1,"a");err!=nil{last=err};fmt.Println(last)}`, "an error is kept in a variable"},
		"read in a closure":         {`func main(){if err:=check(1,"a");err!=nil{func(){fmt.Println(err)}()}}`, "an error is used for more than its text or returning it"},
		"deferred":                  {`func main(){defer check(1,"a")}`, "an error is returned and not checked right away"},
		"a function kept":           {`func main(){f:=check;_=f(1,"a")}`, "a function that returns an error is kept as a value"},
		"a nil pointer as an error": {`type own struct{n int};func(o *own)Error()string{return "own"};func f()error{var o *own;return o};func main(){fmt.Println(f()!=nil)}`, "an error is returned that no rule covers"},
	} {
		t.Run(name, func(t *testing.T) {
			p := checked(t, returnsErrors+test.body)
			j := openProgram(p, nil, map[types.Object]int{}, nil)
			planTogether([]*judge{j}, false)
			if len(j.boxes.functions) > 0 {
				t.Fatal("it goes into a box")
			}
			reasons := ""
			for _, why := range j.boxes.against {
				reasons += why.Reason + "\n"
			}
			if !strings.Contains(reasons, test.why) {
				t.Errorf("no %q in\n%s", test.why, reasons)
			}
		})
	}
}
