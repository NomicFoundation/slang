// SPDX-License-Identifier: MIT
pragma solidity *;

// A Yul variable may take the name of a built-in the target doesn't have,
// unless the name is reserved on every target, and a call by that name binds to
// the variable rather than to the built-in. `mcopy` needs a Cancun target.
contract C {
    function f() public pure {
        assembly {
            let mcopy := 1
            mcopy(1, 2, 3)
        }
    }
}
