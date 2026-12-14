// SPDX-License-Identifier: MIT
pragma solidity *;

// A string literal of 32 bytes, each written as an escape, so its source
// text is longer than 32 characters.
contract C {
    function f() public pure {
        assembly {
            let x := "\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41\x41"
        }
    }
}
