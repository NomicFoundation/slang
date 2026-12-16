// SPDX-License-Identifier: MIT
pragma solidity *;

// The items of an array literal that is assigned to are written to with it. A
// tuple among them is not read, so its component without a value is not
// reported.

contract C {
    function g() internal pure {}

    function f() public pure {
        uint256 x;
        [(g(), x)] = [1];
    }
}
