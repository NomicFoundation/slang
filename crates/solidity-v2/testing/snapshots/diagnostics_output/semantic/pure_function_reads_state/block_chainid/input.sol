// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.chainid`.
contract C {
    function f() public pure returns (uint256) {
        return block.chainid;
    }
}
