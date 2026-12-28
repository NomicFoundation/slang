// SPDX-License-Identifier: MIT
pragma solidity *;

// A suffix skips the Yul scopes, so a called `keccak256.slot` names the global
// function, which takes no suffix, instead of the Yul built-in.
contract C {
    function f() public pure {
        assembly {
            keccak256.slot(0, 0)
        }
    }
}
