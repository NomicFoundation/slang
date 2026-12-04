// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function gets a local Solidity variable as an argument.
contract C {
    function f(uint256 a) public pure returns (uint256 r) {
        assembly {
            function g(x) -> v {
                v := x
            }
            r := g(a)
        }
    }
}
