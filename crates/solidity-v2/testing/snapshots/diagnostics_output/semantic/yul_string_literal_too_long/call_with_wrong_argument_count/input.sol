// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul string literal of 33 bytes is the only argument of a built-in taking two.
contract C {
    function f() public pure {
        assembly {
            mstore("abcdefghijklmnopqrstuvwxyz0123456")
        }
    }
}
