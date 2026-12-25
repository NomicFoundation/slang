// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {}

contract C is A, B {
    // 'B' declares no 'f'.
    function f() public override(A, B) {}
}
