// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. Every component has a value.

contract C {
    function g() internal pure returns (uint256) {
        return 1;
    }

    function f() public pure returns (uint256, uint256) {
        return (g(), 1);
    }

    function h() public pure returns (uint256) {
        return (g());
    }
}
