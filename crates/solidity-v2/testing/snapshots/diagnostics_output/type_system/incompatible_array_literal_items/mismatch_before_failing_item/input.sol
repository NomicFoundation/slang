// SPDX-License-Identifier: MIT
pragma solidity *;

// The first two items have no common type, and the last one cannot be an item
// on its own. Only the last item's problem is reported.

contract C {
    function f() public pure {
        [true, 1, 2**256];
    }
}
