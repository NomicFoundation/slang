// SPDX-License-Identifier: MIT
pragma solidity *;

// An array literal that is assigned to is not a location. That is the only
// problem reported for it, though its items have no common type.

contract C {
    function f() public pure {
        [1, true] = [1, 2];
    }
}
