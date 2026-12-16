// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment to a tuple has no value, so it cannot be an array item.

contract C {
    function f() public pure {
        uint256 x;
        uint256 y;
        [(x, y) = (1, 2)];
    }
}
