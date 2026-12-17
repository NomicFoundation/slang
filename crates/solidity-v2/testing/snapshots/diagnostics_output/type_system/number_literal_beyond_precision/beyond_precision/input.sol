// SPDX-License-Identifier: MIT
pragma solidity *;

// A literal's value may take at most 4096 bits: `1e1233` does, `1e1234` doesn't.

function f() pure {
    uint256 a;
    a = 1e1233 / 1e1233;
    a = 1e1234;
}
