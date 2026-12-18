// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is called.
contract C {
    function f() public pure {
        assembly {
            let x := 1
            x()
        }
    }
}
