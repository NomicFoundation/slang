// SPDX-License-Identifier: MIT
pragma solidity *;

// `erc7201` is a global function from 0.8.35. Before that, solc reports it as
// undeclared, and slang as needing a later version.
contract C {
    function f() public pure {
        assembly {
            let a := erc7201.slot
        }
    }
}
