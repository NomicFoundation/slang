// SPDX-License-Identifier: MIT
pragma solidity *;

// A variable is assigned a built-in yielding no values.
contract C {
    function f() public pure {
        assembly {
            let a
            a := mstore(0, 0)
        }
    }
}
