// SPDX-License-Identifier: MIT
pragma solidity *;

// The array holds mappings as its elements.

contract C {
    mapping(uint256 => uint256)[2] m;

    function f() public view {
        [m];
    }
}
