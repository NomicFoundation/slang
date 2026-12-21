// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul string literal of 32 bytes.
contract C {
    function f() public pure {
        assembly {
            let x := "abcdefghijklmnopqrstuvwxyz012345"
        }
    }
}
