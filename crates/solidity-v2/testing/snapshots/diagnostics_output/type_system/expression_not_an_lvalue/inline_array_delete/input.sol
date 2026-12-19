// SPDX-License-Identifier: MIT
pragma solidity *;

// An array literal is not a location, so it cannot be deleted.

contract C {
    function f() public pure {
        delete [1, 2, 3];
    }
}
