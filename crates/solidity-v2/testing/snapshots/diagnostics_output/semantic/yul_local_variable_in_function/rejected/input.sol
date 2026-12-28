// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul function reads a local Solidity variable.
contract C {
    function f(uint256 a) public pure returns (uint256 r) {
        assembly {
            function g() -> v {
                v := a
            }
            r := g()
        }
    }
}
