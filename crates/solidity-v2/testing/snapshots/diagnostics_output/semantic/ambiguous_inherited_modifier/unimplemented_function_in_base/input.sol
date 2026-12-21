// SPDX-License-Identifier: MIT
pragma solidity *;

abstract contract A {
    modifier m() {
        _;
    }

    function f() public virtual;
}

contract B {
    modifier m() {
        _;
    }
}

contract C is A, B {}
