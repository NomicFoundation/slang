// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses `difficulty`, which Paris removes.
contract C {
    function f() public pure {
        assembly {
            pop(difficulty())
        }
    }
}
