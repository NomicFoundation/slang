// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `swap16`, the last swap instruction.
contract C {
    function f() public pure {
        assembly {
            let swap16 := 0
        }
    }
}
