// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {}

contract C is A, B {
    // Lists 'B' twice, and 'B' declares no 'f'.
    function f() public override(B, B) {}
}
