// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    function f() external view virtual returns (uint) {
        return 1;
    }
}

contract B {
    uint public f;
}

contract C is A, B {}
