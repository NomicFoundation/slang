// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    receive() external payable virtual {}
}

contract C is A {
    // Lists 'A' twice.
    receive() external payable override(A, A) {}
}
