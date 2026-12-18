// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name `PUSH1`: instruction names are lowercase, so it is
// no instruction.
contract C {
    function f() public pure {
        assembly {
            let PUSH1 := 0
        }
    }
}
