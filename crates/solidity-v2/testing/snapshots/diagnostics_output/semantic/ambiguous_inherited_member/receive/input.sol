// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    receive() external payable virtual {}
}

contract B {
    receive() external payable virtual {}
}

contract C is A, B {}
