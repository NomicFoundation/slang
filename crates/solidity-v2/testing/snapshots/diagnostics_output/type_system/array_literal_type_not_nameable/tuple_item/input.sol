// SPDX-License-Identifier: MIT
pragma solidity *;

// A tuple has no type name, so it cannot be the element type of an array.

contract C {
    function f() public pure {
        [(1, 2)];
    }
}
