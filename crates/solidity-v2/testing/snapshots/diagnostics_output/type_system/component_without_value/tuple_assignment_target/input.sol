// SPDX-License-Identifier: MIT
pragma solidity *;

// A tuple that is assigned to holds locations rather than values. A call is
// not one, and that is the only problem reported for it.

contract C {
    function g() internal pure {}

    function f() public pure {
        uint256 x;
        (g(), x) = (1, 2);
    }
}
