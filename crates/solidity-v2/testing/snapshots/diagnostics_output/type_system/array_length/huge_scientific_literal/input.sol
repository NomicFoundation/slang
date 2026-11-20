// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // A scientific literal beyond the 4096 bits of a constant is reported, and
    // so is the invalid array length it makes, without evaluating the literal.
    uint256[1.111111E1111111111111] a;
}
