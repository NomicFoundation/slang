// SPDX-License-Identifier: MIT
pragma solidity *;

// A mapping can only live in storage, and an array literal lives in memory.

contract C {
    mapping(uint256 => uint256) m;

    function f() public view {
        [m];
    }
}
