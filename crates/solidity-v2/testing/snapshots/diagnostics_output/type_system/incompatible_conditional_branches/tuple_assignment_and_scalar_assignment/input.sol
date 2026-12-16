// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f2() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    // Reported: a scalar assignment has the type of its left-hand side.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        cond ? (a, b) = f2() : b = 1;
    }
}
