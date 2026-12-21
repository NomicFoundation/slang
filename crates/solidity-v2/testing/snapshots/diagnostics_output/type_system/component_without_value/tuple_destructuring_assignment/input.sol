// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment to a tuple has no value, so it cannot be a tuple component.

contract C {
    function f() public pure {
        uint256 x;
        uint256 y;
        ((x, y) = (1, 2), 3);
        ((x, y) = (1, 2));
    }
}
