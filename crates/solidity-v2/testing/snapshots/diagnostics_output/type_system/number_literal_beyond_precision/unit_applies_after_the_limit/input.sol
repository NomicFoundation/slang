// SPDX-License-Identifier: MIT
pragma solidity *;

// The 4096-bit limit applies to the literal itself, before its unit: `1e1233`
// fits, so `1e1233 ether` is valid even though its value takes more bits.

function f() pure returns (uint256) {
    return 1e1233 ether / 1e1233 ether;
}
