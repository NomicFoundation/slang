// SPDX-License-Identifier: MIT
pragma solidity *;

fixed constant X = 1;

// Inline assembly reads a fixed-point constant declared at file level.
contract C {
    function f() public pure returns (uint256 r) {
        assembly {
            r := X
        }
    }
}
