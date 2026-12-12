// SPDX-License-Identifier: MIT
pragma solidity *;

// solc declares `require` and `revert` more than once, so it reports them as
// ambiguous rather than as non-variables. Both compilers reject the suffix.
contract C {
    function f() public pure {
        assembly {
            let a := require.slot
            let b := revert.slot
        }
    }
}
