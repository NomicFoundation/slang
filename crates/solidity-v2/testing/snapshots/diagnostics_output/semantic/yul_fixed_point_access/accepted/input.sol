// SPDX-License-Identifier: MIT
pragma solidity *;

// Inline assembly reads an integer parameter.
contract C {
    function f(uint256 x) public pure returns (uint256 r) {
        assembly {
            r := x
        }
    }
}
