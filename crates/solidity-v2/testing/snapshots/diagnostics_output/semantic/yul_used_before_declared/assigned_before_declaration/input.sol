// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is assigned to before its `let`.
contract C {
    function f() public pure {
        assembly {
            x := 1
            let x := 0
        }
    }
}
