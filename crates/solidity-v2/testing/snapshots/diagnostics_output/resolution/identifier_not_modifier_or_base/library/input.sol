// SPDX-License-Identifier: MIT
pragma solidity *;

// A constructor's modifier invocation names a library, which is never a base.
library L {}

contract C {
    constructor() L() {}
}
