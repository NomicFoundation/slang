// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}

    function g() public virtual {}

    function h() public virtual {}
}

contract B {
    function f() public virtual {}

    function g() public virtual {}

    function h() public virtual {}
}

// Each member is ambiguous on its own. They are reported in the order 'A'
// declares them.
contract C is A, B {}
