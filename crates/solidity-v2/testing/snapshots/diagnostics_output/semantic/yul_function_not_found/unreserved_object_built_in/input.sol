// SPDX-License-Identifier: MIT
pragma solidity *;

// A call names `memoryguard`, a built-in of Yul objects only.
contract C {
    function f() public pure {
        assembly {
            pop(memoryguard(0))
        }
    }
}
