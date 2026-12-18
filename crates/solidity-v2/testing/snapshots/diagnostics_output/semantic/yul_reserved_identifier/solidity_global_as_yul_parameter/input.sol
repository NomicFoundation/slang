// SPDX-License-Identifier: MIT
pragma solidity *;

// `sha3` names a Solidity global but no reserved Yul identifier, so a Yul
// function parameter may take it.
contract C {
    function f() public pure {
        assembly {
            function g(sha3) {}
        }
    }
}
