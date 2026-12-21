// SPDX-License-Identifier: MIT
pragma solidity *;

// `staticcall` is a Yul built-in from Byzantium on, but its name is reserved on
// earlier targets too.
contract C {
    function f() public pure {
        assembly {
            let staticcall := 1
        }
    }
}
