// SPDX-License-Identifier: MIT
pragma solidity *;

contract Other {}

contract C {
    // Both the library and the target type are wrong.
    using Other for Undeclared;
}
