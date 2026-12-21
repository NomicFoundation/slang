// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // An exponent's magnitude has to fit in 32 bits, whatever the base.
    // If `0 ** 4294967296` is folded to `0`, the `+ 1` keeps the array from
    // failing for having a zero length.
    uint256[0 ** 4294967296 + 1] a;
    uint256[1 ** 4294967296] b;
    uint256[(-1) ** 4294967296] c;
    uint256[1 ** 4294967295] d;
}
