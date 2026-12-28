// SPDX-License-Identifier: MIT
pragma solidity *;

// `prevrandao` becomes a Yul built-in in 0.8.18, on Paris and later. Each version is
// analyzed at the EVM target its own `solc` defaults to, so the name is free
// until the default target reaches Paris, and reserved from then on.
contract C {
    function f() public pure {
        assembly {
            let prevrandao := 1
        }
    }
}
