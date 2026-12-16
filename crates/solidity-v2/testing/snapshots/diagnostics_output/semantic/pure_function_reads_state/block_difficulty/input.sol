// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.difficulty`.
contract C {
    function f() public pure returns (uint256) {
        return block.difficulty;
    }
}
