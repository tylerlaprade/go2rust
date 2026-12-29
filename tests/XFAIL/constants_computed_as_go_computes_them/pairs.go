package main

import "fmt"

const (
	A = 29
	B = 5
	C = 3
)

func pairs() {
	fmt.Println(A+B+C, (A+B)+C, A+(B+C), A+B-C, (A+B)-C, A+(B-C), A+B*C, (A+B)*C, A+(B*C), A+B/C, (A+B)/C, A+(B/C), A+B%C, (A+B)%C, A+(B%C), A+B&C, (A+B)&C, A+(B&C), A+B|C, (A+B)|C, A+(B|C), A+B^C, (A+B)^C, A+(B^C), A+B&^C, (A+B)&^C, A+(B&^C), A+B<<C, (A+B)<<C, A+(B<<C), A+B>>C, (A+B)>>C, A+(B>>C))
	fmt.Println(A-B+C, (A-B)+C, A-(B+C), A-B-C, (A-B)-C, A-(B-C), A-B*C, (A-B)*C, A-(B*C), A-B/C, (A-B)/C, A-(B/C), A-B%C, (A-B)%C, A-(B%C), A-B&C, (A-B)&C, A-(B&C), A-B|C, (A-B)|C, A-(B|C), A-B^C, (A-B)^C, A-(B^C), A-B&^C, (A-B)&^C, A-(B&^C), A-B<<C, (A-B)<<C, A-(B<<C), A-B>>C, (A-B)>>C, A-(B>>C))
	fmt.Println(A*B+C, (A*B)+C, A*(B+C), A*B-C, (A*B)-C, A*(B-C), A*B*C, (A*B)*C, A*(B*C), A*B/C, (A*B)/C, A*(B/C), A*B%C, (A*B)%C, A*(B%C), A*B&C, (A*B)&C, A*(B&C), A*B|C, (A*B)|C, A*(B|C), A*B^C, (A*B)^C, A*(B^C), A*B&^C, (A*B)&^C, A*(B&^C), A*B<<C, (A*B)<<C, A*(B<<C), A*B>>C, (A*B)>>C, A*(B>>C))
	fmt.Println(A/B+C, (A/B)+C, A/(B+C), A/B-C, (A/B)-C, A/(B-C), A/B*C, (A/B)*C, A/(B*C), A/B/C, (A/B)/C, A/(B/C), A/B%C, (A/B)%C, A/(B%C), A/B&C, (A/B)&C, A/(B&C), A/B|C, (A/B)|C, A/(B|C), A/B^C, (A/B)^C, A/(B^C), A/B&^C, (A/B)&^C, A/(B&^C), A/B<<C, (A/B)<<C, A/(B<<C), A/B>>C, (A/B)>>C)
	fmt.Println(A%B+C, (A%B)+C, A%(B+C), A%B-C, (A%B)-C, A%(B-C), A%B*C, (A%B)*C, A%(B*C), A%B/C, (A%B)/C, A%(B/C), A%B%C, (A%B)%C, A%(B%C), A%B&C, (A%B)&C, A%(B&C), A%B|C, (A%B)|C, A%(B|C), A%B^C, (A%B)^C, A%(B^C), A%B&^C, (A%B)&^C, A%(B&^C), A%B<<C, (A%B)<<C, A%(B<<C), A%B>>C, (A%B)>>C)
	fmt.Println(A&B+C, (A&B)+C, A&(B+C), A&B-C, (A&B)-C, A&(B-C), A&B*C, (A&B)*C, A&(B*C), A&B/C, (A&B)/C, A&(B/C), A&B%C, (A&B)%C, A&(B%C), A&B&C, (A&B)&C, A&(B&C), A&B|C, (A&B)|C, A&(B|C), A&B^C, (A&B)^C, A&(B^C), A&B&^C, (A&B)&^C, A&(B&^C), A&B<<C, (A&B)<<C, A&(B<<C), A&B>>C, (A&B)>>C, A&(B>>C))
	fmt.Println(A|B+C, (A|B)+C, A|(B+C), A|B-C, (A|B)-C, A|(B-C), A|B*C, (A|B)*C, A|(B*C), A|B/C, (A|B)/C, A|(B/C), A|B%C, (A|B)%C, A|(B%C), A|B&C, (A|B)&C, A|(B&C), A|B|C, (A|B)|C, A|(B|C), A|B^C, (A|B)^C, A|(B^C), A|B&^C, (A|B)&^C, A|(B&^C), A|B<<C, (A|B)<<C, A|(B<<C), A|B>>C, (A|B)>>C, A|(B>>C))
	fmt.Println(A^B+C, (A^B)+C, A^(B+C), A^B-C, (A^B)-C, A^(B-C), A^B*C, (A^B)*C, A^(B*C), A^B/C, (A^B)/C, A^(B/C), A^B%C, (A^B)%C, A^(B%C), A^B&C, (A^B)&C, A^(B&C), A^B|C, (A^B)|C, A^(B|C), A^B^C, (A^B)^C, A^(B^C), A^B&^C, (A^B)&^C, A^(B&^C), A^B<<C, (A^B)<<C, A^(B<<C), A^B>>C, (A^B)>>C, A^(B>>C))
	fmt.Println(A&^B+C, (A&^B)+C, A&^(B+C), A&^B-C, (A&^B)-C, A&^(B-C), A&^B*C, (A&^B)*C, A&^(B*C), A&^B/C, (A&^B)/C, A&^(B/C), A&^B%C, (A&^B)%C, A&^(B%C), A&^B&C, (A&^B)&C, A&^(B&C), A&^B|C, (A&^B)|C, A&^(B|C), A&^B^C, (A&^B)^C, A&^(B^C), A&^B&^C, (A&^B)&^C, A&^(B&^C), A&^B<<C, (A&^B)<<C, A&^(B<<C), A&^B>>C, (A&^B)>>C, A&^(B>>C))
	fmt.Println(A<<B+C, (A<<B)+C, A<<(B+C), A<<B-C, (A<<B)-C, A<<(B-C), A<<B*C, (A<<B)*C, A<<(B*C), A<<B/C, (A<<B)/C, A<<(B/C), A<<B%C, (A<<B)%C, A<<(B%C), A<<B&C, (A<<B)&C, A<<(B&C), A<<B|C, (A<<B)|C, A<<(B|C), A<<B^C, (A<<B)^C, A<<(B^C), A<<B&^C, (A<<B)&^C, A<<(B&^C), A<<B<<C, (A<<B)<<C, A<<(B<<C), A<<B>>C, (A<<B)>>C, A<<(B>>C))
	fmt.Println(A>>B+C, (A>>B)+C, A>>(B+C), A>>B-C, (A>>B)-C, A>>(B-C), A>>B*C, (A>>B)*C, A>>(B*C), A>>B/C, (A>>B)/C, A>>(B/C), A>>B%C, (A>>B)%C, A>>(B%C), A>>B&C, (A>>B)&C, A>>(B&C), A>>B|C, (A>>B)|C, A>>(B|C), A>>B^C, (A>>B)^C, A>>(B^C), A>>B&^C, (A>>B)&^C, A>>(B&^C), A>>B<<C, (A>>B)<<C, A>>(B<<C), A>>B>>C, (A>>B)>>C, A>>(B>>C))
}
