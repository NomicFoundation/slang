// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in taking no arguments is called with one.
contract C {
    function f() public pure {
        assembly {
            pop(gas(1))
        }
    }
}
