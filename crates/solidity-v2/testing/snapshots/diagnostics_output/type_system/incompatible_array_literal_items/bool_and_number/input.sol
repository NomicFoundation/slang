// SPDX-License-Identifier: MIT
pragma solidity *;

// Neither item converts to the type of the other.

contract C {
    function f() public pure {
        [1, true];
    }
}
