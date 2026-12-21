// SPDX-License-Identifier: MIT
pragma solidity *;

// A `switch` case is a Yul string literal of 33 bytes.
contract C {
    function f() public pure {
        assembly {
            switch 0
            case "abcdefghijklmnopqrstuvwxyz0123456" {}
            default {}
        }
    }
}
