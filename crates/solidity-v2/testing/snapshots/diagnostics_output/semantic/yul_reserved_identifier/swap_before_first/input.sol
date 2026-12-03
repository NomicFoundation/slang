// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name `swap0`, which is no instruction.
contract C {
    function f() public pure {
        assembly {
            let swap0 := 0
        }
    }
}
