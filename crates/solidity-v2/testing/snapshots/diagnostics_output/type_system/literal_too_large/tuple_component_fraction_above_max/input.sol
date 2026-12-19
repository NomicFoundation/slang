// SPDX-License-Identifier: MIT
pragma solidity *;

// `2**256 - 0.5` is above the largest unsigned value, though its integer part
// is not.

contract C {
    function f() public pure returns (uint256, uint256) {
        return (1, 2**256 - 0.5);
    }
}
