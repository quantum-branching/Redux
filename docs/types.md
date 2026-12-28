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
