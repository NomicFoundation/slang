// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f2() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    function f3() internal pure returns (bool, uint256, uint256) {
        return (true, 1, 2);
    }

    // A tuple assignment has the empty tuple type, whatever its left-hand side,
    // so both branches have the same type.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        cond ? (a, b, ) = f3() : (a, b) = f2();
    }
}
