// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function writes a transient state variable, and a `pure` one reads
// it.
contract C {
    uint256 transient x;

    function write() public view {
        x = 1;
    }

    function read() public pure returns (uint256) {
        return x;
    }
}
