// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {
    function f() public virtual {}
}

contract C is A, B {}

// From 0.8.12 'C' hands down both definitions of 'f'.
contract D is C {}
