// SPDX-License-Identifier: MIT
pragma solidity *;

// The component is reported in the inner tuple only. The outer tuple does not
// report the inner one again.

contract C {
    function g() internal pure {}

    function f() public pure {
        ((g(), 1), 2);
    }
}
