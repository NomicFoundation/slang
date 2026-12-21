// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() virtual {
        _;
    }
}

contract B {
    function m() external {}
}

contract C is A, B {
    // Overriding 'A.m' is valid, but 'B.m' is a function.
    modifier m() override {
        _;
    }
}
