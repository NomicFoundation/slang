// SPDX-License-Identifier: MIT
pragma solidity *;

// An expression statement yields a value.
contract C {
    function f() public pure {
        assembly {
            mload(0)
        }
    }
}
