# Primitive Types

For integer types there will be some variable width types to match architectures. This allows programmers to control how different architectures are handled. Meanwhile other primitives will have a specified size that all CPUs must emulate.

## Integers

`iX` represents signed integers with `X` bits  
`iXn` represents signed integers with `>= X` bits  
`isize` represents signed integers the size of a word  
`iptr` represents signed integers the size of a pointer (this would be for unsafe blocks)

`uX` represents unsigned integers with `X` bits  
`uXn` represents unsigned integers with `>= X` bits  
`usize` represents unsigned integers the size of a word  
`uptr` represents unsigned integers the size of a pointer (this would be for unsafe blocks)

## Floating Point

`fX` represents floating point with `X` bits where `X` must be a power of 2 that is greater than 4\. In the case `X == 8`, the specific behavior is technically undefined but `E3M4` is recommended. Otherwise `IEEE 754` compatibility should be met unless a compilation command specifies otherwise.

`fsize` represent floating point with word size (this word size is float specific and is not necessarily equal to integer word size)

`sX.Y` represents signed fixed point with X bit signed integer, Y bit fractional

`ssize.size` represents an signed fixed point with one int word dedicated to the signed integer and one int word dedicated to the fraction.

`fX.Y` represents unsigned fixed point with X bit unsigned integer, Y bit fractional

`fsize.size` represents an unsigned fixed point with one int word dedicated to the integer and one int word dedicated to the fraction.

## Characters

`char` represents an ASCII character. ASCII characters must be supported or emulated. This means that `>= 7` bits is generally required to store a character. If an architecture doesn't use ASCII, all values must be mapped from ASCII to the device’s convention.

## Booleans

`bool` represents a boolean value and should always be equivalent in usage to `u1` with `1 = true` and `0 = false`.

# Non-primtive Types

## Option Type

Some times a value may or may not exist. In which case, you should handle it via an option type. Before you can access the value, you must unwrap the value which defines a code block for if the value exists (`Some`) and if it doesn't (`None`).

In the `Some` block, you can reference the value as a real value.

If the value is referenced in the `None` block, it must be referenced as an `option` type. Therefore best practice is to not set any variables to the an `option` value in the `None` block

Option types also allow indirection of object such as for linked lists.

```redux
struct LinkedIntList {
  int head;
  option LinkedIntList tail;
}

fn int get_last(LinkedIntList list) {
  unwrap(list.tail) {
    return get_last(list.tail);
  } {
    return list.head;
  }
}
```

## Template Types

Some types come in families. To allow for efficient Redux code, using angled brackets allows you to declare a type with any value in the angled brackets.

```redux
struct LinkedList<type a> {
  a head;
  option a tail;
}

fn a LinkedList get_last(LinkedList<type a>) {
  unwrap(list.tail) {
    return get_last(list.tail);
  } {
    return list.head;
  }
}
```

## Arrays

Arrays can be thought of as templated structs (`struct Array<type t, usize n>`) with repeated elements that can be referenced as `type[usize size]`. Each element can be retrieved using brackets, assuming there is a bound check for the access. An array index without a proper bounds check will result in a compilation error.

```redux
fn option usize get(int[usize size] arr, usize idx) {
  if(idx > size) {
    return None;
  }

  return arr[idx];
}
```
