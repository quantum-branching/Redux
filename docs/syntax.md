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
* `if`
* `else`
* `while`
* `unsafe`
* `catch`
* `option`
* `unwrap`

## Function Declarations

Functions must be declared starting with `fn`, its return type, the function name, and the arguments (type name) in parenthesis.

```redux
fn usize sum(usize x, usize y) {
	return x + y;
}
```

## Struct Declarations

Structs must be declared starting with `struct` and its name. Then all of it's components are listed in curly brackets as if you are initializing variables but without the `let` keyword.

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
| 10 | Bitwise OR | `\|` | Left to Right |
| 11 | Bitwise AND | `&&` | Left to Right |
| 12 | Bitwise XOR | `^^` | Left to Right |
| 13 | Bitwise OR | `\|\|` | Left to Right |
| 14 | Assignment | `=`, `+=`, `-=`. `*=`, `/=`, `%=`, `<<=`, `>>=`, `&=`, `^=`, `\|=` | Right to Left |

## Missing Operators

There are no `++`, `--`, or `?:` operators.  
Incrementing and decrementing must instead happen on its own line: `variable += 1;`  
Similarly, ternary operators must be expanded into `if`-`else` statements

## Literals

Number literals start with some `0-9` digit and by default are decimal literals

Prefix:
* `0b` marks a binary literal, `2-9` become invalid digits
* `0o` marka an octal literal, `8` and `9` become invalid digits
* `0x` marks a hexadecimal literal, `A-F` become valid digits

All number literals can use underscores within the number except for at the beginning

Decimal number literals can also contain one `.` which can be stored in fixed point or floating point variables

Character literals are wrapped in single quotes `'` while string literals are wrapped in double quotes `"`

There are only two boolean literals `true` and `false` however any non-zero number and zero number, respectively, will suffice.
