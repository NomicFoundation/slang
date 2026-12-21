// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f(uint[] calldata) external pure {}
}

contract B {
    function f(uint[] memory) internal pure {}
}

contract C is A, B {}
