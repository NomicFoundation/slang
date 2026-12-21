// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {}

contract C is A {
    // 'A' declares no 'f'.
    function f() public override(A) {}
}
