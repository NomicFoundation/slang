// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses `basefee`, which exists from 0.8.7.
contract C {
    function f() public pure {
        assembly {
            pop(basefee())
        }
    }
}
