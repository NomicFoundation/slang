// SPDX-License-Identifier: MIT
pragma solidity *;

// An array literal is not a location, so it cannot be a component of a tuple
// that is assigned to.

contract C {
    function f() public pure {
        uint256 x;
        ([1, 2, 3], x) = ([4, 5, 6], 1);
    }
}
