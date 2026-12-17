// SPDX-License-Identifier: MIT
pragma solidity *;

// An exponent beyond `i32` is invalid, whatever the mantissa.

function f() pure returns (uint256) {
    return 1e2147483648;
}
