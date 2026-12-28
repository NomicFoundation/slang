// SPDX-License-Identifier: MIT
pragma solidity *;

// A variable is declared from a built-in yielding no values.
contract C {
    function f() public pure {
        assembly {
            let a := mstore(0, 0)
        }
    }
}
