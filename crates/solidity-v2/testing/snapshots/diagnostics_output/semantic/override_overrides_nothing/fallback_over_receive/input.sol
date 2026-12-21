// SPDX-License-Identifier: MIT
pragma solidity *;

contract A {
    receive() external payable {}
}

contract C is A {
    // A fallback does not override a receive.
    fallback() external override {}
}
