// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable takes the name of `memoryguard`, a built-in of Yul objects that is not reserved.
contract C {
    function f() public pure {
        assembly {
            let memoryguard := 0
        }
    }
}
