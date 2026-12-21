// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f2() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    // Both branches are tuple assignments with the same left-hand side.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        cond ? (a, b) = f2() : (a, b) = f2();
    }
}
