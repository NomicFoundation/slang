// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.prevrandao`, which exists from 0.8.18.
contract C {
    function f() public pure returns (uint256) {
        return block.prevrandao;
    }
}
