// SPDX-License-Identifier: MIT
pragma solidity *;

// A string literal of 33 bytes, each written as an escape.
contract C {
    function f() public pure {
        assembly {
            let x := "\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41"
        }
    }
}
