// SPDX-License-Identifier: MIT
pragma solidity *;

// An unsigned and a signed integer of the same width do not convert to each
// other.

contract C {
    function f() public pure {
        [uint8(1), int8(1)];
    }
}
