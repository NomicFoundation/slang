// SPDX-License-Identifier: MIT
pragma solidity *;

// Each component without a value is reported, wherever it is in the tuple.

contract C {
    function g() internal pure {}

    function f() public pure {
        (g(), 1);
        (1, ());

        uint256 x;
        (x, delete x);
    }
}
