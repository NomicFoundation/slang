// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}

    function f(uint) public virtual {}
}

contract B {
    function f() public virtual {}

    function f(uint) public virtual {}
}

// Each overload is ambiguous on its own.
contract C is A, B {}
