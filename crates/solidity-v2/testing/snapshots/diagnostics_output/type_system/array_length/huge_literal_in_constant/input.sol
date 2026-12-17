// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // A literal beyond the 4096 bits of a constant is reported once, at the
    // constant's initializer, and not as an invalid array length too.
    uint256 constant N = 1e5000;
    uint256[N] a;
}
