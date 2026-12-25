// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() public virtual;
}

abstract contract B {
    function f() public virtual;
}

contract C is A, B {}
