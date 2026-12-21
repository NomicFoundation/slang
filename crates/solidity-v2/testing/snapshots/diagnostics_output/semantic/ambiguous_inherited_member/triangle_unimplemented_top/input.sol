// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    function f() public virtual;
}

contract B is A {
    function f() public virtual override {}
}

// 'B.f' overrides 'A.f', which has no implementation.
contract C is A, B {}
