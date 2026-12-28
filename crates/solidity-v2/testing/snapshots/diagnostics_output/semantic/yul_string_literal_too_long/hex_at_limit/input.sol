// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul hex string literal of 32 bytes.
contract C {
    function f() public pure {
        assembly {
            let x := hex"4141414141414141414141414141414141414141414141414141414141414141"
        }
    }
}
