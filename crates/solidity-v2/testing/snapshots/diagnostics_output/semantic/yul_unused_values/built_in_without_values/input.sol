// SPDX-License-Identifier: MIT
pragma solidity *;

// An expression statement calls a built-in yielding no values.
contract C {
    function f() public pure {
        assembly {
            mstore(0, 0)
        }
    }
}
