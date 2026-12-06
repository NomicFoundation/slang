// SPDX-License-Identifier: MIT
pragma solidity *;

// A built-in that is not available does not reserve its name, so a Yul function
// can be declared under it, and a call by that name must resolve to the
// function rather than to the built-in. `mcopy` needs a Cancun target.
contract C {
    function f() public pure {
        assembly {
            function mcopy(a, b, c) {}
            mcopy(1, 2, 3)
        }
    }
}
