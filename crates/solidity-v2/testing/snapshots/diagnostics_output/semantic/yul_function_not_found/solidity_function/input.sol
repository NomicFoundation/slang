// SPDX-License-Identifier: MIT
pragma solidity *;

// Yul calls a Solidity function.
contract C {
    function foo() internal pure returns (uint256) {
        return 1;
    }

    function f() public pure returns (uint256 r) {
        assembly {
            r := foo()
        }
    }
}
