// SPDX-License-Identifier: MIT
pragma solidity *;

// The struct holds a mapping through one of its members.

contract C {
    struct S {
        mapping(uint256 => uint256) m;
    }

    S s;

    function f() public view {
        [s];
    }
}
