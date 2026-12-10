// SPDX-License-Identifier: MIT
pragma solidity *;

// Inline assembly reads a fixed-point parameter.
contract C {
    function f(fixed x) public pure returns (uint256 r) {
        assembly {
            r := x
        }
    }
}
