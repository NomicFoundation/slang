// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B {
    modifier m() {
        _;
    }
}

contract C is A, B {}

// 'C' hands down one modifier per name in every version.
contract D is C {}
