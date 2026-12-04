// SPDX-License-Identifier: MIT
pragma solidity *;

// Two variables are assigned the two values of a call.
contract C {
    function f() public pure returns (uint256 a, uint256 b) {
        assembly {
            function pair() -> x, y {
                x := 1
                y := 2
            }
            a, b := pair()
        }
    }
}
