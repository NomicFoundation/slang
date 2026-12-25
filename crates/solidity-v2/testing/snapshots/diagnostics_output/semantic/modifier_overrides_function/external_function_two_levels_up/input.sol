// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function m() external {}
}

contract B is A {}

contract C is B {
    modifier m() {
        _;
    }
}
