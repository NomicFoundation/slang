// SPDX-License-Identifier: MIT
pragma solidity *;

// `basefee` becomes a Yul built-in in 0.8.7, on London and later. Each version is
// analyzed at the EVM target its own `solc` defaults to, so the name is free
// until the default target reaches London, and reserved from then on.
contract C {
    function f() public pure {
        assembly {
            let basefee := 1
        }
    }
}
