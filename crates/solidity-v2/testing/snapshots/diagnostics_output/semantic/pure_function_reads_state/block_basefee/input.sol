// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.basefee`, which exists from 0.8.7.
contract C {
    function f() public pure returns (uint256) {
        return block.basefee;
    }
}
