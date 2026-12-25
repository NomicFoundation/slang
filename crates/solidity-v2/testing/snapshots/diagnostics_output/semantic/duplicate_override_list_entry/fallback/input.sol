// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    fallback() external virtual {}
}

contract C is A {
    // Lists 'A' twice.
    fallback() external override(A, A) {}
}
