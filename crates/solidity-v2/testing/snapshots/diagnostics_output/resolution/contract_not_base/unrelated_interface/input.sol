// SPDX-License-Identifier: MIT
pragma solidity *;

// A constructor invokes an interface that is not one of its bases.
interface I {}

contract C {
    constructor() I() {}
}
