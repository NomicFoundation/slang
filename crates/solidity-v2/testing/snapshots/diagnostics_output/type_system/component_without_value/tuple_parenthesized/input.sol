// SPDX-License-Identifier: MIT
pragma solidity *;

// Parentheses around a single component are checked too.

contract C {
    function g() internal pure {}

    function f() public pure {
        (g());
    }
}
