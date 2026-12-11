// SPDX-License-Identifier: MIT
pragma solidity *;

// `type` is a Solidity global, so a Yul variable of that name shadows it.
contract C {
    function f() public pure {
        assembly {
            let type := 1
        }
    }
}
