// SPDX-License-Identifier: MIT
pragma solidity *;

// The largest and the smallest literals that fit a type are accepted. A single
// parenthesized literal is not a component of its own, so it may be larger.

contract C {
    function f() public pure returns (uint256, int256) {
        return (2**256 - 1, -2**255);
    }

    function g() public pure returns (uint256) {
        return (2**256) - 1;
    }
}
