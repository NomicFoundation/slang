// SPDX-License-Identifier: MIT
pragma solidity *;

// The empty tuple `()` has no value either.

contract C {
    function f() public pure {
        [()];
    }
}
