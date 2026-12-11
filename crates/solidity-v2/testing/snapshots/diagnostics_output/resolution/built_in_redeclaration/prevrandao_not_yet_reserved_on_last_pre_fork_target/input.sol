// SPDX-License-Identifier: MIT
pragma solidity *;

// On London, the target before Paris, `prevrandao` is no built-in, so its name
// stays free at every language version.
contract C {
    function f() public pure {
        assembly {
            let prevrandao := 1
        }
    }
}
