// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {
    function f() public virtual {}
}

contract C is A, B {
    // Leaves out 'B'.
    function f() public override(A) {}
}
