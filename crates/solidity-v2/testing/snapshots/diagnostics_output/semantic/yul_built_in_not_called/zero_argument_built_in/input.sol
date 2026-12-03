// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in taking no arguments is used as a value.
contract C {
    function f() public pure {
        assembly {
            let x := gas
        }
    }
}
