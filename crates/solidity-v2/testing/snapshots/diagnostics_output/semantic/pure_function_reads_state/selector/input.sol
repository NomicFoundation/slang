// SPDX-License-Identifier: MIT
pragma solidity *;

// Only the selector of a function named through `this` is free of reads.
contract C {
    function() external stored;

    function f() external {}

    function ofStoredPointer() public pure returns (bytes4) {
        return stored.selector;
    }

    function addressOfOwnFunction() public pure returns (address) {
        return this.f.address;
    }

    function parenthesized() public pure returns (bytes4) {
        return (this).f.selector;
    }
}
