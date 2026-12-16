// SPDX-License-Identifier: MIT
pragma solidity *;

// `-2**255 - 0.5` is below the smallest signed value, though its integer part
// is not.

contract C {
    function f() public pure returns (int256, int256) {
        return (1, -2**255 - 0.5);
    }
}
