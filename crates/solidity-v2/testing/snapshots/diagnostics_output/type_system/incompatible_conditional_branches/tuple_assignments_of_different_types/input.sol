// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() internal pure returns (bool, uint256) {
        return (true, 1);
    }

    function fr() internal pure returns (uint256, bool) {
        return (1, true);
    }

    // Both branches have the empty tuple type, even though their left-hand
    // sides have different types.
    function g(bool cond) public pure returns (bool a, uint256 b) {
        uint256 c;
        bool d;
        cond ? (a, b) = f() : (c, d) = fr();
        c;
        d;
    }
}
