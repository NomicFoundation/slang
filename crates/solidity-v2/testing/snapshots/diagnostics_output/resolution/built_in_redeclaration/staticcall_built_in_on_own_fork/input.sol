// SPDX-License-Identifier: MIT
pragma solidity *;

// On Byzantium, `staticcall` is a Yul built-in, so its declaration is a built-in
// redeclaration.
contract C {
    function f() public pure {
        assembly {
            let staticcall := 1
        }
    }
}
