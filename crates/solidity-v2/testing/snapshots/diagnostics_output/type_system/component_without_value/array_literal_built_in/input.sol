// SPDX-License-Identifier: MIT
pragma solidity *;

// `pop` removes the last element without returning it.

contract C {
    uint256[] values;

    function f() public {
        [values.pop()];
    }
}
