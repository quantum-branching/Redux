# Basic Language Structure

* Every statement must be terminated by a semicolon  
* Comments starts with `//` and end with a newline or start with `/*` and end with `*/`  
* Documentation comments start with `///` and end with a newline or start with `/**` and end with `**/`

## Reserved Keywords

* `fn`
* `let`
* `port`
* `include`
* `struct`
* `return`
* `while`
* `unsafe`

## Function Declarations

Functions must be declared starting with `fn`, its return type, the function name, and the arguments (type name) in parenthesis.

```redux
fn usize sum(usize x, usize y) {
	return x + y;
}
```

## Struct Declarations

```redux
struct Person {
	mut String name;
	usize age;
}
```

## Variable Declarations

Variables must be declared with `let`, type, variable name, and optionally an initial value. If left uninitialized, this value can be treated as all 0s.

```redux
let usize age = 21;
```

## Operation Order

Operators are evaluated with the following priorities where operators in the same priority are evaluated from left to right

| Priority | Description | Operators | Associativity |
| :---- | :---- | :---- | :---- |
| 1 | Parenthesis, Functions, Object Access  | `(`, `)`, `[`, `]`, `.`  | Left to Right |
| 2 | Unary Plus/Minus, Negation | `+`, `-`, `~`, `!` | Right to Left |
| 3 | Multiplication/Division Operators | `*`, `/`, `%` | Left to Right |
| 4 | Addition/Subtraction Operators | `+`, `-` | Left to Right |
| 5 | Bitshift Operators | `<<`, `>>` | Left to Right |
| 6 | Relational operators | `<`, `>`, `>=`, `<=` | Left to Right |
| 7 | Equality/Inequality operators | `==`, `!=` | Left to Right |
| 8 | Bitwise AND | `&` | Left to Right |
| 9 | Bitwise XOR | `^` | Left to Right |
| 10 | Bitwise OR | `|` | Left to Right |
| 11 | Bitwise AND | `&&` | Left to Right |
| 12 | Bitwise XOR | `^^` | Left to Right |
| 13 | Bitwise OR | `||` | Left to Right |
| 14 | Assignment | `=`, `+=`, `-=`. `*=`, `/=`, `%=`, `<<=`, `>>=`, `&=`, `^=`, `|=` | Right to Left |
| 15 | Commas | `,` | Left to Right |

## Missing Operators

There are no `++`, `--`, or `?:` operators.  
Incrementing and decrementing must instead happen on its own line: \`variable \+= 1;\`  
Similarly, ternary operators must be expanded into if else statements
