// SPDX-License-Identifier: MIT
pragma solidity *;

// A negative exponent holds the denominator to the limit: `1e-1232` and
// `1e-1233` fit in 4096 bits, `1e-1234` doesn't.

function f() pure {
    uint256 a;
    a = 1e-1232 / 1e-1232;
    a = 1e-1233 / 1e-1233;
    a = 1e-1234;
}
