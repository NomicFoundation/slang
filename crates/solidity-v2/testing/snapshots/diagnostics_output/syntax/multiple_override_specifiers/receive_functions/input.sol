// SPDX-License-Identifier: MIT
pragma solidity *;

contract B {
    receive() external payable virtual {}
}

contract C is B {
    receive() external payable override override {}
}
