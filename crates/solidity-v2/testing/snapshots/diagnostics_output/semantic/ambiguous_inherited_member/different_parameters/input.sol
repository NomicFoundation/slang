// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B {
    function f(uint) public virtual {}
}

contract C is A, B {}
