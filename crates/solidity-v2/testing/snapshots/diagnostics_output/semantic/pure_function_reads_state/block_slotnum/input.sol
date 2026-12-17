// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads `block.slotnum`, which exists from 0.8.37.
contract C {
    function f() public pure returns (uint64) {
        return block.slotnum;
    }
}
