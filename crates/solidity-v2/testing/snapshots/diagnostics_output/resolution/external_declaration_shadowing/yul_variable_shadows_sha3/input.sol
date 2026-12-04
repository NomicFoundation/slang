// SPDX-License-Identifier: MIT
pragma solidity *;

// `sha3` is a Solidity global, so a Yul variable of that name shadows it.
contract C {
    function f() public pure {
        assembly {
            let sha3 := 1
        }
    }
}
