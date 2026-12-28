// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in taking no arguments is assigned to.
contract C {
    function f() public pure {
        assembly {
            gas := 1
        }
    }
}
