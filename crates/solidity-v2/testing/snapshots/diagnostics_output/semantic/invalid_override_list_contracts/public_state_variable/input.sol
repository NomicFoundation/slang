// SPDX-License-Identifier: MIT
pragma solidity *;

interface A {
    function f() external returns (uint256);
}

interface B {}

contract C is A {
    // 'B' declares no 'f'.
    uint256 public override(A, B) f;
}
