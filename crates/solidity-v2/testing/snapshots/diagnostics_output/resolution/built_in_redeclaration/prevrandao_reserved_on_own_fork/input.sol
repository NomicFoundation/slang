// SPDX-License-Identifier: MIT
pragma solidity *;

// On Paris, `prevrandao` is a Yul built-in at every language version that has it.
contract C {
    function f() public pure {
        assembly {
            let prevrandao := 1
        }
    }
}
