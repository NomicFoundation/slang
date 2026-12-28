// SPDX-License-Identifier: MIT
pragma solidity *;

// `clz` becomes a Yul built-in in 0.8.31, on Osaka and later. Each version is
// analyzed at the EVM target its own `solc` defaults to, so the name is free
// until the default target reaches Osaka, and reserved from then on.
contract C {
    function f() public pure {
        assembly {
            let clz := 1
        }
    }
}
