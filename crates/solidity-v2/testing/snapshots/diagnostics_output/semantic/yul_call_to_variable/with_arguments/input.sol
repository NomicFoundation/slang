// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable is called with arguments.
contract C {
    function f() public pure {
        assembly {
            let x := 1
            x(1, 2)
        }
    }
}
