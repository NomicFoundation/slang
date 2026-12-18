// SPDX-License-Identifier: MIT
pragma solidity *;

// Two variables are assigned a single value.
contract C {
    function f() public pure returns (uint256 a, uint256 b) {
        assembly {
            a, b := 1
        }
    }
}
