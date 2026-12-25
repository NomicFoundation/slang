// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m(uint x) {
        _;
    }
}

contract B {
    modifier m() {
        _;
    }
}

contract C is A, B {}
