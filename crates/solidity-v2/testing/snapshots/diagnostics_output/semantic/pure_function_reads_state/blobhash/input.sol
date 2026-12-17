// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function calls `blobhash`, which exists from 0.8.24.
contract C {
    function f() public pure returns (bytes32) {
        return blobhash(0);
    }
}
