// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B is A {}

contract C is B {
    modifier m() {
        _;
    }
}
