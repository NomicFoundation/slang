// SPDX-License-Identifier: MIT
pragma solidity *;

// `suicide` is a Solidity global, so a Yul variable of that name shadows it.
contract C {
    function f() public pure {
        assembly {
            let suicide := 1
        }
    }
}
