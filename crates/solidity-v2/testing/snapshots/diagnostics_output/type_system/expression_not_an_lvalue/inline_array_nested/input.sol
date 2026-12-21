// SPDX-License-Identifier: MIT
pragma solidity *;

// An array literal in an array literal that is assigned to is written to with
// it. Only the outer one is reported.

contract C {
    function f() public pure {
        [[1, 2]] = [[3, 4]];
    }
}
