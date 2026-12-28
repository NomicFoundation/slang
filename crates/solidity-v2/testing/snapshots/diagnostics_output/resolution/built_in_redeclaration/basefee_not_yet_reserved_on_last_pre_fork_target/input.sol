// SPDX-License-Identifier: MIT
pragma solidity *;

// On Berlin, the target before London, `basefee` is no built-in, so its name stays
// free at every language version.
contract C {
    function f() public pure {
        assembly {
            let basefee := 1
        }
    }
}
