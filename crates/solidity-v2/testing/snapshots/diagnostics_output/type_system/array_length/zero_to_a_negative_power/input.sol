// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // `0 ** -1` is `1 / 0`, a division by zero. If it is folded to `0`
    // instead, the `+ 1` keeps the array from failing for having a zero
    // length.
    uint256[0 ** -1 + 1] a;
}
