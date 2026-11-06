// SPDX-License-Identifier: MIT
pragma solidity *;

struct S {
    uint256 a;
}

// Reported on the name, not on the arguments.
contract C is S(1) {}
