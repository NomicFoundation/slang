// SPDX-License-Identifier: MIT
pragma solidity *;

// `suicide` names a Solidity global but no reserved Yul identifier, so a Yul
// function return variable may take it.
contract C {
    function f() public pure {
        assembly {
            function g() -> suicide {}
        }
    }
}
