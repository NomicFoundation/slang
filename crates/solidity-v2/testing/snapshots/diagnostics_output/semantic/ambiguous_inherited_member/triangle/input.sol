// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() public virtual {}
}

contract B is A {
    function f() public virtual override {}
}

// 'A.f' is reached directly and through 'B.f', and has an implementation.
contract C is A, B {}
