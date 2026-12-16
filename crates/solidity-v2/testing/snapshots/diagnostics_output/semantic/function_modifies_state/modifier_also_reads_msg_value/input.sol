// SPDX-License-Identifier: MIT
pragma solidity *;

// A modifier asks only for the most that its body needs. Here that is being
// `payable`, which an internal function need not be, so the write is missed.
contract C {
    uint256 x;

    modifier writesAndReadsValue() {
        x = msg.value;
        _;
    }

    function f() internal view writesAndReadsValue {}
}
