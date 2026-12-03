// SPDX-License-Identifier: MIT
pragma solidity *;

// A call whose callee is a literal, not a function name.
contract C {
    function f() public pure {
        assembly {
            pop(0x10())
        }
    }
}
