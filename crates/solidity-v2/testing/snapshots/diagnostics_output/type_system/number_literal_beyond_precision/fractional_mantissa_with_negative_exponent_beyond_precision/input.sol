// SPDX-License-Identifier: MIT
pragma solidity *;

// A fractional mantissa adds its own denominator to a negative exponent's:
// `0.5e-1232` fits in 4096 bits, `0.5e-1233` doesn't, though `1e-1233` does.

function f() pure {
    uint256 a;
    a = 0.5e-1232 / 0.5e-1232;
    a = 0.5e-1233;
}
