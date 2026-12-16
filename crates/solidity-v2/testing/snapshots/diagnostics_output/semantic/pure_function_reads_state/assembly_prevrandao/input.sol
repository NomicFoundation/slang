// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses `prevrandao`, which exists from 0.8.18 and Paris.
contract C {
    function f() public pure {
        assembly {
            pop(prevrandao())
        }
    }
}
