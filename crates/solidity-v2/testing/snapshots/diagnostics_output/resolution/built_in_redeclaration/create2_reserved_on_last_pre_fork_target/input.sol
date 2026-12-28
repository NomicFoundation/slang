// SPDX-License-Identifier: MIT
pragma solidity *;

// `create2` is a Yul built-in from Constantinople on, but its name is reserved on
// Byzantium, the target before it, too.
contract C {
    function f() public pure {
        assembly {
            let create2 := 1
        }
    }
}
