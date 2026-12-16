// SPDX-License-Identifier: MIT
pragma solidity *;

// `g` returns nothing, so a call to it has no value to put in the array.

contract C {
    function g() internal pure {}

    function f() public pure {
        [g()];
    }
}
