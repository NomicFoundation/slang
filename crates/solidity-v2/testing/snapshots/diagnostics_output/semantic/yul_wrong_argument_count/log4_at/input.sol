// SPDX-License-Identifier: MIT
pragma solidity *;

// `log4` is called with its six arguments.
contract C {
    function f() public {
        assembly {
            log4(0, 0, 0, 0, 0, 0)
        }
    }
}
