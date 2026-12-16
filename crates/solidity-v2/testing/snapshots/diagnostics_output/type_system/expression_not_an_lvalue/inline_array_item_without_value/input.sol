// SPDX-License-Identifier: MIT
pragma solidity *;

// An array literal that is assigned to is not a location. That is the only
// problem reported for it, though its item has no value.

contract C {
    function g() internal pure {}

    function f() public pure {
        [g()] = [1];
    }
}
