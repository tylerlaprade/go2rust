package main

import (
	"fmt"
	"math"
)

type MyInt int
type MyStr string
type B uint8
type MyFloat float32
type Inner struct {
	A int8
	B []string
}
type Embedded struct{ Z uint16 }
type S struct {
	A int
	B string
	C bool
	D float64
	e []int8
	F Inner
	Embedded
	_ int32
}
type K struct {
	A int
	B string
}
type Empty struct{}
type G[T any] struct {
	V T
	W []T
}
type Bytes []byte

var v0 = int8(-128)
var v1 = int16(32767)
var v2 = int32(-1)
var v3 = int32(1234567)
var v4 = int(0)
var v5 = int(-42)
var v6 = rune(65)
var v7 = rune(0x1F600)
var v8 = int32(0x110000)
var v9 = int(0xD800)
var v10 = int64(-9223372036854775808)
var v11 = uint8(200)
var v12 = uint8(0)
var v13 = uint16(65535)
var v14 = uint32(4294967295)
var v15 = uint64(18446744073709551615)
var v16 = uintptr(4096)
var v17 = MyInt(7)
var v18 = true
var v19 = false
var v20 = ""
var v21 = "héllo, 世界"
var v22 = "\xff\xfea\xe2\x82"
var v23 = MyStr("日本")
var v24 = "plain"
var v25 = []string{"a", "", "é\xff"}
var v26 = []string(nil)
var v27 = [2]MyStr{"x", "yy"}
var v28 = []byte("hé\xffy")
var v29 = []byte(nil)
var v30 = []byte{}
var v31 = [3]byte{1, 2, 255}
var v32 = []B{1, 2}
var v33 = Bytes("ok")
var v34 = [][]byte{[]byte("ab"), nil}
var v35 = []int16{-3, 0, 300}
var v36 = [2]uint32{1, 2}
var v37 = []bool{true, false}
var v38 = []MyInt{}
var v39 = 0.0
var v40 = math.Copysign(0, -1)
var v41 = math.NaN()
var v42 = math.Inf(1)
var v43 = math.Inf(-1)
var v44 = 1e6
var v45 = 123456789.0
var v46 = 999999.5
var v47 = 1e21
var v48 = 5e-324
var v49 = 0.00001
var v50 = 0.1 + 0.2
var v51 = -2.5
var v52 = 1.0 / 3
var v53 = 2.5
var v54 = float32(0.1)
var v55 = float32(16777216)
var v56 = MyFloat(-1e-7)
var v57 = []float64{1, 1e6, -0.5}
var v58 = []float32{0.1, 3e7}
var v59 = S{A: -1, B: "b", C: true, D: 1e7, e: []int8{-1, 2}, F: Inner{3, []string{"q"}}, Embedded: Embedded{9}}
var v60 = &S{B: "\xff"}
var v61 = (*S)(nil)
var v62 = Empty{}
var v63 = &Empty{}
var v64 = struct{ X, Y int }{1, -2}
var v65 = []K{{1, "a"}, {2, ""}}
var v66 = G[int]{1, []int{2}}
var v67 = &G[string]{"s", nil}
var v68 = [2][2]int{{1, 2}, {3, 4}}
var v69 = &[]int{1, 2}
var v70 = &[2]bool{true}
var v71 = (*[]int)(nil)
var v72 = map[string]int{"b": 2, "a": 1, "é": 3, "": 0}
var v73 = map[int]string(nil)
var v74 = map[int]string{3: "c", -1: "m", 2: "b"}
var v75 = map[uint64]int8{1: 1, 18446744073709551615: 2, 7: 3}
var v76 = map[bool]int{true: 1, false: 0}
var v77 = map[float64]bool{math.NaN(): true, math.Inf(1): false, -1.5: true, 0: false}
var v78 = map[[2]int8]string{{1, 2}: "x", {1, -2}: "y", {0, 9}: "z"}
var v79 = map[K]Inner{{2, "a"}: {1, nil}, {1, "z"}: {2, []string{"w"}}, {1, "b"}: {3, nil}}
var v80 = map[MyStr][]int{"k": {1}, "j": nil}
var v81 = &map[string]bool{"t": true}
var v82 = (*map[int]int)(nil)
var v83 = map[int8]map[string]int{1: {"b": 1, "a": 2}, -1: nil}
var v84 = map[rune]rune{97: 98, 65: 66}
var v85 = map[float32]string{0.1: "t", -2: "n"}

func f0() {
	fmt.Println(fmt.Sprintf("1 é%+v|%-+g|", v27, v42))
	fmt.Println("["+fmt.Sprintln(v10, v68, v13)+"]", 2)
	fmt.Println("", 2)
	fmt.Println("["+fmt.Sprintln(v55, v15)+"]", 4)
	fmt.Println("", 4)
	fmt.Println(fmt.Sprintf("6 é%5.v|%+0v|", v6, v29))
	fmt.Printf("7 %12.7t|100%%\n", v62)
	fmt.Printf("9 %+01f|100%%\n", v51)
	fmt.Println(fmt.Sprintf("11 é%01v|% x|", v82, v79))
	fmt.Println(v19, v63, v51)
	fmt.Println("", 12)
	fmt.Println(fmt.Sprintf("14 é%.v|%5.2v|", v27, v78))
	fmt.Println(v29, v25, v81)
	fmt.Println("", 19)
	fmt.Printf("24 %0v|100%%\n", v54)
	fmt.Printf("25 %+0.0T|100%%\n", v20)
	fmt.Print(v79, v16)
	fmt.Println("", 28)
	fmt.Printf("29 %12f|100%%\n", v50)
	fmt.Printf("30 %12.2v|100%%\n", v34)
	fmt.Println(v27, v55, v40)
	fmt.Println("", 32)
	fmt.Println(fmt.Sprintf("33 é%30v|%-+5e|", v43, v49))
	fmt.Printf("35 %-1d|100%%\n", v66)
	fmt.Printf("36 % v|100%%\n", v70)
	fmt.Printf("37 %-012.0v|100%%\n", v71)
	fmt.Printf("43 %- 1v|100%%\n", v33)
	fmt.Println(fmt.Sprintf("47 é%12v|%+012v|", v74, v80))
	fmt.Printf("52 %+.0X|100%%\n", v3)
	fmt.Printf("53 %- .2v|100%%\n", v31)
	fmt.Println(fmt.Sprintf("58 é%-12.7v|%+ 012.7E|", v30, v51))
	fmt.Println("["+fmt.Sprintln(v74, v35)+"]", 60)
	fmt.Println("", 60)
	fmt.Println(fmt.Sprintf("64 é%012.v|%-012v|", v34, v18))
	fmt.Printf("67 % 1.0X|100%%\n", v23)
	fmt.Printf("70 %-+12.2o|100%%\n", v29)
	fmt.Printf("75 % .7X|100%%\n", v13)
	fmt.Println(fmt.Sprintf("76 é%05v|% 0.7v|", v62, v3))
	fmt.Println("["+fmt.Sprint(v81, v33, v44, v50)+"]", 79)
	fmt.Println("", 79)
	fmt.Println(v24, v79)
	fmt.Println("", 80)
	fmt.Println("["+fmt.Sprintln(v5, v85)+"]", 83)
	fmt.Println("", 83)
	fmt.Println(fmt.Sprintf("85 é% 12v|%-30.T|", v65, v67))
	fmt.Println(fmt.Sprintf("88 é%+.7v|%12v|", v26, v34))
	fmt.Println(fmt.Sprintf("91 é%0.2v|%-12.0X|", v26, v30))
	fmt.Println(fmt.Sprintf("97 é%-05.0v|%0.X|", v21, v26))
	fmt.Println(fmt.Sprintf("101 é%+ 30.v|%F|", v78, v50))
	fmt.Println(fmt.Sprintf("102 é%012.0v|%-05v|", v6, v46))
	fmt.Printf("103 % 12.7d|100%%\n", v34)
	fmt.Print()
	fmt.Println("", 108)
	fmt.Println(fmt.Sprintf("114 é%-12.2v|%30.2X|", v17, v28))
	fmt.Printf("115 %30.2X|100%%\n", v26)
	fmt.Printf("116 %#012x|100%%\n", v17)
	fmt.Println("["+fmt.Sprintln(v53)+"]", 117)
	fmt.Println("", 117)
	fmt.Println(v81, v4, v2)
	fmt.Println("", 118)
	fmt.Printf("124 %v|100%%\n", v51)
	fmt.Printf("125 % 5e|100%%\n", v55)
	fmt.Printf("126 % T|100%%\n", v63)
	fmt.Printf("128 %30x|100%%\n", v2)
	fmt.Println(fmt.Sprintf("130 é%v|%12.2X|", v64, v5))
	fmt.Println(fmt.Sprintf("131 é% 30v|%0.X|", v16, v25))
	fmt.Println(fmt.Sprintf("137 é%30v|%.v|", v29, v82))
	fmt.Printf("140 %30s|100%%\n", v27)
	fmt.Println(fmt.Sprintf("144 é%+ v|%v|", v61, v51))
	fmt.Println(fmt.Sprintf("145 é%-1v|% 1.2v|", v19, v63))
	fmt.Println("["+fmt.Sprintln(v79, v78)+"]", 148)
	fmt.Println("", 148)
	fmt.Printf("152 %E|100%%\n", v55)
	fmt.Println(fmt.Sprintf("160 é%5.v|%-1f|", v31, v49))
	fmt.Println("["+fmt.Sprint(v53)+"]", 161)
	fmt.Println("", 161)
	fmt.Printf("166 %12X|100%%\n", v24)
	fmt.Println("["+fmt.Sprintln()+"]", 169)
	fmt.Println("", 169)
	fmt.Printf("174 %0b|100%%\n", v35)
	fmt.Println(fmt.Sprintf("176 é% 30.v|%#0.2x|", v7, v13))
	fmt.Printf("182 %#012s|100%%\n", v28)
	fmt.Print(v54, v29)
	fmt.Println("", 184)
	fmt.Println(fmt.Sprintf("185 é%12v|%+x|", v21, v38))
	fmt.Println(fmt.Sprintf("187 é% v|%+X|", v50, v35))
	fmt.Println("["+fmt.Sprintln()+"]", 190)
	fmt.Println("", 190)
	fmt.Printf("195 % v|100%%\n", v16)
	fmt.Printf("196 %-012v|100%%\n", v65)
	fmt.Printf("198 %-05v|100%%\n", v73)
	fmt.Print(v24, v19)
	fmt.Println("", 203)
	fmt.Printf("204 %.0v|100%%\n", v36)
	fmt.Print(v56)
	fmt.Println("", 205)
	fmt.Printf("208 % 12.v|100%%\n", v75)
	fmt.Println("["+fmt.Sprint(v34)+"]", 211)
	fmt.Println("", 211)
	fmt.Println(v9, v35, v19)
	fmt.Println("", 215)
	fmt.Printf("217 %1.o|100%%\n", v32)
	fmt.Printf("220 %30v|100%%\n", v5)
	fmt.Printf("221 % 5v|100%%\n", v0)
	fmt.Println(v67, v22, v70)
	fmt.Println("", 224)
	fmt.Printf("225 %-12.0v|100%%\n", v26)
	fmt.Println(fmt.Sprintf("227 é%0v|%-.e|", v39, v50))
	fmt.Println(fmt.Sprintf("229 é%30v|% E|", v17, v57))
	fmt.Print(v42)
	fmt.Println("", 231)
	fmt.Println(fmt.Sprintf("233 é%.0v|%+.0v|", v18, v84))
	fmt.Printf("234 %-+5.7X|100%%\n", v29)
	fmt.Printf("235 %+12.t|100%%\n", v37)
	fmt.Println("["+fmt.Sprint(v78, v28)+"]", 236)
	fmt.Println("", 236)
	fmt.Println("["+fmt.Sprint(v69, v21, v17, v44)+"]", 244)
	fmt.Println("", 244)
	fmt.Println("["+fmt.Sprintln(v44)+"]", 246)
	fmt.Println("", 246)
	fmt.Printf("248 %-# 1.0X|100%%\n", v21)
	fmt.Println(fmt.Sprintf("249 é%12v|% 01.0X|", v42, v66))
	fmt.Println("["+fmt.Sprint(v57, v29, v13, v22)+"]", 250)
	fmt.Println("", 250)
	fmt.Printf("255 %v|100%%\n", v68)
	fmt.Printf("258 %+ d|100%%\n", v11)
	fmt.Printf("259 %-+0.v|100%%\n", v84)
	fmt.Printf("262 %-#5x|100%%\n", v34)
}
func f1() {
	fmt.Printf("263 %.7F|100%%\n", v54)
	fmt.Printf("272 %30.v|100%%\n", v8)
	fmt.Printf("273 % 30.v|100%%\n", v79)
	fmt.Println(fmt.Sprintf("275 é% 30.7v|%1F|", v84, v58))
	fmt.Println("["+fmt.Sprintln(v33, v7)+"]", 276)
	fmt.Println("", 276)
	fmt.Print(v20, v47, v68, v83)
	fmt.Println("", 278)
	fmt.Println(fmt.Sprintf("281 é%-12.7v|%1.X|", v35, v15))
	fmt.Printf("282 %.X|100%%\n", v7)
	fmt.Println(fmt.Sprintf("283 é%+05.0v|%1.v|", v72, v65))
	fmt.Printf("286 %30.t|100%%\n", v18)
	fmt.Printf("287 % 12.0x|100%%\n", v31)
	fmt.Println(fmt.Sprintf("291 é%-.v|%+12v|", v22, v1))
	fmt.Println(fmt.Sprintf("292 é%+1.2v|%+v|", v7, v77))
	fmt.Println(fmt.Sprintf("295 é%-12v|% 05s|", v4, v62))
	fmt.Println(v51, v65)
	fmt.Println("", 296)
	fmt.Println(fmt.Sprintf("298 é%.v|%d|", v78, v33))
	fmt.Println(fmt.Sprintf("299 é%-1v|%-v|", v53, v85))
	fmt.Printf("300 %12v|100%%\n", v6)
	fmt.Printf("301 % 1x|100%%\n", v15)
	fmt.Printf("307 %+ 1v|100%%\n", v5)
	fmt.Printf("308 %-.7X|100%%\n", v26)
	fmt.Printf("312 %+030X|100%%\n", v24)
	fmt.Println(fmt.Sprintf("318 é%5v|%.0f|", v27, v50))
	fmt.Println(fmt.Sprintf("322 é%-0v|%+.0o|", v78, v30))
	fmt.Println("["+fmt.Sprintln(v3, v23, v17, v29)+"]", 323)
	fmt.Println("", 323)
	fmt.Print()
	fmt.Println("", 325)
	fmt.Println()
	fmt.Println("", 327)
	fmt.Printf("330 %5x|100%%\n", v73)
	fmt.Printf("337 %T|100%%\n", v6)
	fmt.Println("["+fmt.Sprintln(v49)+"]", 345)
	fmt.Println("", 345)
	fmt.Println(fmt.Sprintf("359 é% 01v|%0.2v|", v73, v74))
	fmt.Println(v20, v75, v20)
	fmt.Println("", 360)
	fmt.Println(fmt.Sprintf("366 é%1v|%01.7x|", v63, v2))
	fmt.Print(v42)
	fmt.Println("", 367)
	fmt.Print()
	fmt.Println("", 371)
	fmt.Printf("372 %1.0v|100%%\n", v5)
	fmt.Printf("374 %-12T|100%%\n", v6)
	fmt.Println("["+fmt.Sprint()+"]", 377)
	fmt.Println("", 377)
	fmt.Println(fmt.Sprintf("382 é%+5v|% .T|", v75, v66))
	fmt.Printf("385 %+1.c|100%%\n", v28)
	fmt.Printf("388 %+5.0X|100%%\n", v12)
	fmt.Printf("394 %12v|100%%\n", v35)
	fmt.Printf("395 %30.7v|100%%\n", v16)
	fmt.Println()
	fmt.Println("", 399)
	fmt.Println(v2)
	fmt.Println("", 402)
	fmt.Printf("410 % 5v|100%%\n", v14)
	fmt.Println(fmt.Sprintf("416 é%-30.7v|%01.v|", v28, v35))
	fmt.Println(fmt.Sprintf("419 é% .0v|%#5b|", v71, v15))
	fmt.Println(v71)
	fmt.Println("", 420)
	fmt.Println(fmt.Sprintf("422 é%+0.v|%-30X|", v78, v5))
	fmt.Printf("424 %+0X|100%%\n", v35)
	fmt.Println(fmt.Sprintf("426 é%.0v|%#X|", v15, v36))
	fmt.Printf("430 %-v|100%%\n", v17)
	fmt.Printf("431 %.0v|100%%\n", v26)
	fmt.Println(fmt.Sprintf("435 é%- 05v|%012d|", v17, v34))
	fmt.Println("["+fmt.Sprintln(v73, v7)+"]", 436)
	fmt.Println("", 436)
	fmt.Printf("442 %+5x|100%%\n", v16)
	fmt.Printf("448 %+05s|100%%\n", v62)
	fmt.Println(fmt.Sprintf("450 é% 12.2v|%+5v|", v82, v53))
	fmt.Printf("451 %-# x|100%%\n", v13)
	fmt.Printf("452 %+05.7d|100%%\n", v31)
	fmt.Printf("455 % E|100%%\n", v57)
	fmt.Println("["+fmt.Sprintln(v39, v59, v4, v45)+"]", 458)
	fmt.Println("", 458)
	fmt.Println(fmt.Sprintf("459 é%05v|%.2T|", v17, v79))
	fmt.Println("["+fmt.Sprintln(v13, v67, v39, v65)+"]", 460)
	fmt.Println("", 460)
	fmt.Printf("461 %-.v|100%%\n", v4)
	fmt.Printf("462 %030x|100%%\n", v68)
	fmt.Printf("464 %1.2x|100%%\n", v4)
	fmt.Println("["+fmt.Sprint(v74, v41, v4)+"]", 466)
	fmt.Println("", 466)
	fmt.Println("["+fmt.Sprint(v1, v42, v6)+"]", 468)
	fmt.Println("", 468)
	fmt.Print()
	fmt.Println("", 471)
	fmt.Print(v39, v32, v13, v50)
	fmt.Println("", 473)
	fmt.Printf("474 %12T|100%%\n", v10)
	fmt.Println("["+fmt.Sprint(v27, v51, v41, v14)+"]", 475)
	fmt.Println("", 475)
	fmt.Printf("482 %12.0c|100%%\n", v7)
	fmt.Println()
	fmt.Println("", 483)
	fmt.Print(v33, v63, v30)
	fmt.Println("", 484)
	fmt.Printf("486 %30.2v|100%%\n", v10)
	fmt.Println("["+fmt.Sprint()+"]", 490)
	fmt.Println("", 490)
	fmt.Printf("491 %030.2f|100%%\n", v44)
	fmt.Printf("495 %1v|100%%\n", v37)
	fmt.Println(fmt.Sprintf("497 é% .0v|% 01.7x|", v29, v79))
	fmt.Print(v53)
	fmt.Println("", 500)
	fmt.Printf("503 %.0c|100%%\n", v34)
	fmt.Println(fmt.Sprintf("505 é%1v|%30.2v|", v53, v13))
	fmt.Println("["+fmt.Sprintln(v14, v80)+"]", 510)
	fmt.Println("", 510)
	fmt.Println(fmt.Sprintf("514 é%-030v|%01v|", v68, v77))
	fmt.Printf("518 %1.0x|100%%\n", v72)
	fmt.Printf("519 %+ 05.0v|100%%\n", v2)
	fmt.Println("["+fmt.Sprintln()+"]", 522)
	fmt.Println("", 522)
	fmt.Println(fmt.Sprintf("526 é%-+ v|% 12x|", v2, v73))
	fmt.Printf("529 %+# 12x|100%%\n", v65)
	fmt.Println("["+fmt.Sprint(v56, v46)+"]", 531)
	fmt.Println("", 531)
	fmt.Println(fmt.Sprintf("537 é%v|%5.7v|", v70, v6))
	fmt.Printf("539 %#030.0b|100%%\n", v16)
	fmt.Printf("540 %1x|100%%\n", v5)
	fmt.Println("["+fmt.Sprint(v17, v82, v38)+"]", 542)
	fmt.Println("", 542)
	fmt.Println("["+fmt.Sprintln(v10, v64, v56, v82)+"]", 543)
	fmt.Println("", 543)
	fmt.Println(v15, v17, v51)
	fmt.Println("", 544)
	fmt.Printf("546 %-+012X|100%%\n", v2)
}
func f2() {
	fmt.Println(v56)
	fmt.Println("", 549)
	fmt.Println(fmt.Sprintf("550 é% 12.0v|%-+5.7v|", v84, v84))
	fmt.Println(fmt.Sprintf("553 é%01.0v|%12.v|", v71, v27))
	fmt.Println("["+fmt.Sprintln()+"]", 556)
	fmt.Println("", 556)
	fmt.Println(fmt.Sprintf("559 é%012v|%.2d|", v1, v75))
	fmt.Println(fmt.Sprintf("561 é%1v|%30.2T|", v24, v42))
	fmt.Println("["+fmt.Sprint(v51, v6, v54, v20)+"]", 565)
	fmt.Println("", 565)
	fmt.Printf("566 %01v|100%%\n", v79)
	fmt.Println(fmt.Sprintf("569 é%+30v|% 12.v|", v19, v79))
	fmt.Println("["+fmt.Sprint(v30, v2, v1)+"]", 571)
	fmt.Println("", 571)
	fmt.Printf("577 %0x|100%%\n", v38)
	fmt.Printf("580 %-.7v|100%%\n", v79)
	fmt.Printf("585 %- 5.E|100%%\n", v47)
	fmt.Println(v24)
	fmt.Println("", 586)
	fmt.Println("["+fmt.Sprint()+"]", 591)
	fmt.Println("", 591)
	fmt.Println("["+fmt.Sprint()+"]", 592)
	fmt.Println("", 592)
	fmt.Printf("598 %.v|100%%\n", v66)
	fmt.Printf("599 %01.0v|100%%\n", v5)
	fmt.Println(v20, v6, v55)
	fmt.Println("", 603)
	fmt.Printf("605 %12v|100%%\n", v13)
	fmt.Printf("612 %-30.7v|100%%\n", v7)
	fmt.Println(fmt.Sprintf("615 é% 12.2v|%30.7v|", v68, v0))
	fmt.Printf("618 %30.7T|100%%\n", v71)
	fmt.Println("["+fmt.Sprintln(v44, v15)+"]", 620)
	fmt.Println("", 620)
	fmt.Println("["+fmt.Sprint(v24, v63)+"]", 621)
	fmt.Println("", 621)
	fmt.Printf("622 % 1g|100%%\n", v45)
	fmt.Print(v72, v81, v74, v49)
	fmt.Println("", 624)
	fmt.Println(fmt.Sprintf("625 é%-+v|%1.2c|", v54, v14))
	fmt.Printf("627 %v|100%%\n", v42)
	fmt.Println("["+fmt.Sprint()+"]", 628)
	fmt.Println("", 628)
	fmt.Println("["+fmt.Sprintln(v42)+"]", 629)
	fmt.Println("", 629)
	fmt.Printf("635 % 30v|100%%\n", v6)
	fmt.Println(fmt.Sprintf("637 é% 30.2v|%+1.X|", v70, v8))
	fmt.Println(fmt.Sprintf("638 é%-+ .2v|%1.f|", v26, v54))
	fmt.Println("["+fmt.Sprintln(v37)+"]", 647)
	fmt.Println("", 647)
	fmt.Println("["+fmt.Sprintln(v43)+"]", 648)
	fmt.Println("", 648)
	fmt.Println(fmt.Sprintf("650 é%5v|%1T|", v85, v66))
	fmt.Printf("651 %v|100%%\n", v24)
	fmt.Println()
	fmt.Println("", 653)
	fmt.Print(v2)
	fmt.Println("", 655)
	fmt.Println(fmt.Sprintf("661 é%-+12v|%+12.2f|", v57, v50))
	fmt.Printf("662 % 30v|100%%\n", v63)
	fmt.Println(fmt.Sprintf("663 é% 5v|%012.0t|", v12, v62))
	fmt.Println(fmt.Sprintf("664 é%-1.2v|%+1o|", v20, v13))
	fmt.Println(fmt.Sprintf("667 é%-30v|%+5b|", v45, v38))
	fmt.Printf("669 %5s|100%%\n", v30)
	fmt.Println(fmt.Sprintf("671 é% 1v|%.o|", v6, v68))
	fmt.Println(fmt.Sprintf("675 é% 5v|%+01.2d|", v29, v4))
	fmt.Printf("677 %30x|100%%\n", v68)
	fmt.Println("["+fmt.Sprint(v21)+"]", 683)
	fmt.Println("", 683)
	fmt.Println(fmt.Sprintf("685 é%.2v|%.7v|", v84, v23))
	fmt.Println(fmt.Sprintf("689 é%v|%c|", v47, v13))
	fmt.Printf("690 %+12.c|100%%\n", v7)
	fmt.Println("["+fmt.Sprint(v27, v75, v65)+"]", 692)
	fmt.Println("", 692)
	fmt.Println(v12, v55, v83)
	fmt.Println("", 693)
	fmt.Printf("694 %- 30.v|100%%\n", v37)
	fmt.Println(fmt.Sprintf("695 é% .7v|%- 1X|", v70, v34))
	fmt.Println("["+fmt.Sprint(v82)+"]", 699)
	fmt.Println("", 699)
}
func main() {
	f0()
	f1()
	f2()
}
