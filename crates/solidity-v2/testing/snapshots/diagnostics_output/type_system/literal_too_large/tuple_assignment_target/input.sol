// SPDX-License-Identifier: MIT
pragma solidity *;

// A tuple that is assigned to holds locations rather than values. A literal is
// not one, and that is the only problem reported for it.

contract C {
    function f() public pure {
        uint256 x;
        (2**256, x) = (1, 2);
    }
}
