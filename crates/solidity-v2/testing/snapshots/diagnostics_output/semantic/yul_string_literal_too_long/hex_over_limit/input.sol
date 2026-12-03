// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul hex string literal of 33 bytes.
contract C {
    function f() public pure {
        assembly {
            let x := hex"414141414141414141414141414141414141414141414141414141414141414141"
        }
    }
}
