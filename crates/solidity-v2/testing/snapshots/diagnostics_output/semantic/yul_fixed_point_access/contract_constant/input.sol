// SPDX-License-Identifier: MIT
pragma solidity *;

// Inline assembly reads a fixed-point constant declared in the contract.
contract C {
    fixed constant X = 1;

    function f() public pure returns (uint256 r) {
        assembly {
            r := X
        }
    }
}
