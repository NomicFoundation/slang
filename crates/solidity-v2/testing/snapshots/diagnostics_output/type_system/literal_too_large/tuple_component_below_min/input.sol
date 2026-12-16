// SPDX-License-Identifier: MIT
pragma solidity *;

// No signed integer type holds `-2**255 - 1`.

contract C {
    function f() public pure returns (int256, int256) {
        return (1, -2**255 - 1);
    }
}
