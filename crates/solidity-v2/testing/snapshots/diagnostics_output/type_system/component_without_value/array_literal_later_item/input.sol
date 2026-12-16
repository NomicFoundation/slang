// SPDX-License-Identifier: MIT
pragma solidity *;

// An item without a value is reported wherever it is in the array.

contract C {
    function g() internal pure {}

    function f() public pure {
        [1, g()];
    }
}
