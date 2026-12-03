// SPDX-License-Identifier: MIT
pragma solidity *;

// The value of the expression is popped.
contract C {
    function f() public pure {
        assembly {
            pop(mload(0))
        }
    }
}
