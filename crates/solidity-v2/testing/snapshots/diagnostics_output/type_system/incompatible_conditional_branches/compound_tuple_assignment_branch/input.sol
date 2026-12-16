// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f2() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    // A compound assignment to a tuple is not allowed, but it
    // still has the empty tuple type, like the other branch.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        cond ? (a, b) += f2() : (a, b) = f2();
    }
}
