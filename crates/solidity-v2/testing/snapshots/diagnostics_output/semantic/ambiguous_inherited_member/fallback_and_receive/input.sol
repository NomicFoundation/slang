// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    fallback() external virtual {}
}

contract B {
    receive() external payable virtual {}
}

contract C is A, B {}
