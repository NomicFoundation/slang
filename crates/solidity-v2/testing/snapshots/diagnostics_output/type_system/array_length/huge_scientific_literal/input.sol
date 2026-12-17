// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // A scientific literal beyond the 4096 bits of a constant is reported once,
    // without evaluating the literal, and not as an invalid array length too.
    uint256[1.111111E1111111111111] a;
}
