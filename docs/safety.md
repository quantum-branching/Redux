# Safety

Redux uses a compile-time safety system to ensure that potentially unsafe operations are either checked or explicitly assumed by the programmer.

The safety system is based on two main constructs: unsafe and catch.

## Unsafe Blocks

Unsafe blocks declare assumptions that the compiler cannot guarantee to be true. These assumptions must either be handled by a matching catch or propagated to the calling scope.

An unsafe block that has an uncaught assumption can produce undefined behavior.

Unsafe blocks can declare multiple assumptions using angled brackets.

```redux
unsafe<IllegalArrayIndex arr> {
  return arr[idx];
}
```

In this example, the programmer is assuming that idx is a valid index into arr.

Unsafe assumptions can also be declared at the function level. This allows functions to communicate their safety requirements to callers without generating their own safety checks.

```redux
unsafe<IllegalArrayIndex arr> fn i8 get(i8[usize n] arr, usize idx) {
  return arr[idx];
}
```

Functions with unsafe assumptions require the caller to provide an appropriate catch to become safe again.

## Catch Blocks

Catch blocks establish runtime checks for unsafe assumptions. If an assumption is violated, execution transfers to the catch block.

A catch declaration specifies the potential error, the object associated with that error, and the value being checked.

```redux
catch<IllegalArrayIndex arr>(idx) {
  return 0;
}

unsafe<IllegalArrayIndex arr> {
  return arr[idx];
}
```

Catch blocks can handle multiple assumptions:

```redux
catch<IllegalArrayIndex arr, IllegalArrayIndex new>(idx) {
  return new;
}

unsafe<IllegalArrayIndex arr, IllegalArrayIndex new> {
  new[idx] = arr[idx];
}
```

A catch can handle an unsafe block when the unsafe block's assumptions are a subset of the catch's declared assumptions.

## Assumption Inheritance

Unsafe assumptions are inherited by nested blocks. If a block does not handle an inherited assumption, that assumption must continue propagating outwards.

If an assumption reaches a scope where it cannot be handled or propagated, the compiler produces an error.

This prevents unsafe assumptions from being silently discarded through nested blocks or control flow.

## Catch Invalidation

Catch guarantees are only applicable while the values being checked remain unchanged.

If a value referenced by a catch is reassigned, that catch can no longer handle unsafe assumptions involving that value.

For example:

```redux
catch<IllegalArrayIndex arr>(idx) {
  return 0;
}

unsafe<IllegalArrayIndex arr> {
  return arr[idx];
}

idx = 10;

unsafe<IllegalArrayIndex arr> {
  return arr[idx];
}
```

The first unsafe block is covered by the catch. However, the second is not, because idx has been reassigned.

This prevents previously established safety checks from being incorrectly reused after the underlying values have changed.

## Catch Redirection

It is best to divert control flow from catch to prevent reaching the unsafe block. However, that is not always possible or convenient. Therefore if a catch statement caught an error and the catch statement did not divert control flow away from the unsafe block, the unsafe block will be skipped automatically.
