// SPDX-License-Identifier: MIT
pragma solidity *;

// On Shanghai, the target before Cancun, `mcopy` is no built-in, so its name stays
// free at every language version.
contract C {
    function f() public pure {
        assembly {
            let mcopy := 1
        }
    }
}
