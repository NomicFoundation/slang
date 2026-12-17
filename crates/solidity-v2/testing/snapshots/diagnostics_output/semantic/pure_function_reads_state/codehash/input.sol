// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function reads the code hash of an address.
contract C {
    function f() public pure returns (bytes32) {
        return address(0).codehash;
    }
}
