// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name `swap17`, which is no instruction.
contract C {
    function f() public pure {
        assembly {
            let swap17 := 0
        }
    }
}
