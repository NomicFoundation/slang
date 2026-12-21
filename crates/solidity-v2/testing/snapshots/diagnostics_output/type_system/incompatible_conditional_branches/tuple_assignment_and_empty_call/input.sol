// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f2() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    function v() internal pure {}

    // A tuple assignment and a call returning nothing both have the empty
    // tuple type.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        cond ? (a, b) = f2() : v();
    }
}
