// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.blobbasefee`, which exists from 0.8.24.
contract C {
    function f() public pure returns (uint256) {
        return block.blobbasefee;
    }
}
