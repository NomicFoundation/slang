// SPDX-License-Identifier: MIT
pragma solidity *;

// A constructor may invoke the constructor of a contract base.
contract A {}

contract C is A {
    constructor() A() {}
}
