// SPDX-License-Identifier: MIT
pragma solidity *;

// A constructor invokes its own contract, which is not one of its bases.
contract C {
    constructor() C() {}
}
