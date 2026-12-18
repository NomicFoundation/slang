// SPDX-License-Identifier: MIT
pragma solidity *;

// An assignment targets the slot of a storage pointer twice.
contract C {
    uint256[] s;

    function f() public view {
        uint256[] storage p = s;
        assembly {
            function pair() -> x, y {}
            p.slot, p.slot := pair()
        }
    }
}
