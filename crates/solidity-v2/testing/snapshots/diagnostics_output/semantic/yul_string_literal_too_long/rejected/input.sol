// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul string literal of 33 bytes.
contract C {
    function f() public pure {
        assembly {
            let x := "abcdefghijklmnopqrstuvwxyz0123456"
        }
    }
}
