// SPDX-License-Identifier: MIT
pragma solidity *;

// A zero mantissa is zero whatever its exponent, which isn't even read.

function f() pure returns (uint256, uint256) {
    return (0e123456789, 0e2147483648);
}
