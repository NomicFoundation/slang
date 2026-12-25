// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    modifier m() {
        _;
    }
}

contract B {
    function m() external {}
}

contract C is A, B {
    modifier m() {
        _;
    }
}
